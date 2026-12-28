use std::path::Path;

use ian_lint_core::file::rs::RsFile;
use ian_lint_shared_rule::rs::exception_code::diagnose;

#[test]
fn a_constant_error_code_passes() {
    let source = "\
fn build(err: Error) {
    let _ = exception!(code = CODE, \"message\");
    let _ = exception!(severity = Severity::Warn, code = CODE, \"message\", source = err);
    let _ = exception!(code = error_code(&err), \"message\");
    let _ = exception!(code = CODE, \"message\", source = exception!(code = OTHER, \"inner\"));
}
";
    assert!(diagnose(Path::new("src/app.rs"), &RsFile::parse(source).unwrap()).is_empty());
}

#[test]
fn a_string_literal_error_code_fails() {
    let source = "\
fn build() {
    let _ = exception!(code = \"CODE\", \"message\");
    let _ = exception!(
        severity = Severity::Warn,
        code = \"CODE\",
        \"message\",
    );
    let _ = exception!(code = CODE, \"message\", source = exception!(code = \"INNER\", \"inner\"));
}
";
    let found = diagnose(Path::new("src/app.rs"), &RsFile::parse(source).unwrap());
    assert_eq!(found.len(), 3);
    assert_eq!(found[0].line, 2);
    assert_eq!(found[0].rule.id, "exception-code");
    assert_eq!(found[0].problem, "The error code in `exception!` is a string literal.");
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Pass a constant for the error code.");
    assert_eq!(found[1].line, 5);
    assert_eq!(found[2].line, 8);
    assert!(found.iter().all(|item| item.problem == found[0].problem));
    assert!(found.iter().all(|item| item.fix.as_deref().unwrap_or_default() == found[0].fix.as_deref().unwrap_or_default()));
}

#[test]
fn a_file_that_is_not_in_src_passes() {
    let source = "\
fn build() {
    let _ = exception!(code = \"CODE\", \"message\");
}
";
    assert!(diagnose(Path::new("tests/app.rs"), &RsFile::parse(source).unwrap()).is_empty());
}

#[test]
fn a_string_literal_error_code_in_another_macro_call_fails() {
    let source = "\
fn build() {
    let _ = vec![exception!(code = \"CODE\", \"message\")];
    exception!(code = \"CODE\", \"message\");
}
";
    let lines: Vec<_> = diagnose(Path::new("src/app.rs"), &RsFile::parse(source).unwrap()).into_iter().map(|item| item.line).collect();
    assert_eq!(lines, vec![2, 3]);
}
#[test]
fn an_error_code_in_a_nested_macro_call_is_reported_one_time() {
    let source = "\
fn build() {
    let _ = exception!(code = \"OUTER\", format!(\"{}\", exception!(code = \"INNER\", \"inner\")), source = exception!(code = \"SOURCE\", \"source\"));
}
";
    assert_eq!(diagnose(Path::new("src/app.rs"), &RsFile::parse(source).unwrap()).len(), 3);
}
