use std::path::Path;

use ian_lint_core::file::rs::RsFile;
use ian_lint_shared_rule::rs::result_type::diagnose;

#[test]
fn a_result_of_exception_passes() {
    let source = "\
fn read() -> Result<String, Exception> {
    Ok(String::new())
}

struct Tube;

impl Tube {
    fn load(&self) -> Result<(), crate::exception::Exception> {
        Ok(())
    }
}

impl std::io::Read for Tube {
    fn read(&mut self, _buf: &mut [u8]) -> Result<usize, std::io::Error> {
        Ok(0)
    }
}

fn fine() -> i32 {
    1
}
";
    assert!(diagnose(Path::new("src/tube.rs"), &RsFile::parse(source).unwrap()).is_empty());
}

#[test]
fn a_result_with_another_error_fails() {
    let source = "\
fn read() -> Result<String, std::io::Error> {
    Ok(String::new())
}

struct Tube;

impl Tube {
    fn load(&self) -> io::Result<()> {
        Ok(())
    }
}
";
    let found = diagnose(Path::new("src/tube.rs"), &RsFile::parse(source).unwrap());
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].line, 1);
    assert_eq!(found[0].rule.id, "result-type");
    assert_eq!(found[0].problem, "`read` does not return `Result<T, Exception>`.");
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Return `Result<T, Exception>`.");
    assert_eq!(found[1].line, 8);
    assert_eq!(found[1].problem, "`load` does not return `Result<T, Exception>`.");
    assert!(found.iter().all(|item| item.fix.as_deref().unwrap_or_default() == found[0].fix.as_deref().unwrap_or_default()));
}

#[test]
fn a_result_in_a_trait_method_and_in_a_type_is_checked() {
    let source = "\
trait Field {
    fn from_value(value: Option<String>) -> Result<Self, Exception>;
    fn parse(value: &str) -> Result<Self, String>;
}

fn load() -> impl Future<Output = Result<u8, Exception>> + Send {
    async { Ok(1) }
}

fn stream() -> Pin<Box<dyn Stream<Item = Result<Bytes, io::Error>> + Send>> {
    todo()
}

fn first() -> Option<Result<u8, &'static str>> {
    None
}
";
    let lines: Vec<_> = diagnose(Path::new("src/tube.rs"), &RsFile::parse(source).unwrap()).into_iter().map(|item| item.line).collect();
    assert_eq!(lines, [3, 10, 14]);
}

#[test]
fn a_result_alias_with_no_type_argument_fails() {
    let source = "\
fn show() -> fmt::Result {
    Ok(())
}
";
    let found = diagnose(Path::new("src/tube.rs"), &RsFile::parse(source).unwrap());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].problem, "`show` does not return `Result<T, Exception>`.");
}

#[test]
fn an_exception_in_parentheses_fails() {
    let source = "\
fn read() -> Result<String, (Exception)> {
    Ok(String::new())
}
";
    assert_eq!(diagnose(Path::new("src/tube.rs"), &RsFile::parse(source).unwrap()).len(), 1);
}
