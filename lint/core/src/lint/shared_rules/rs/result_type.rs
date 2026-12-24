use std::path::Path;

use syn::GenericArgument;
use syn::ImplItem;
use syn::Item;
use syn::PathArguments;
use syn::ReturnType;
use syn::Signature;
use syn::TraitItem;
use syn::Type;
use syn::spanned::Spanned;

use crate::diagnostic::Diagnostic;
use crate::file::rs::RsFile;
use crate::file::rs::node::Node;
use crate::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "result-type",
    reason: Some("A failure is an `Exception`. A trait impl keeps the trait's error type."),
};

pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for item in file.modules().flatten() {
        if let Item::Fn(function) = item {
            diagnostics.extend(check(path, &function.sig, function));
        } else if let Item::Impl(block) = item
            && block.trait_.is_none()
        {
            for impl_item in &block.items {
                if let ImplItem::Fn(method) = impl_item {
                    diagnostics.extend(check(path, &method.sig, method));
                }
            }
        } else if let Item::Trait(definition) = item {
            for trait_item in &definition.items {
                if let TraitItem::Fn(method) = trait_item {
                    diagnostics.extend(check(path, &method.sig, method));
                }
            }
        }
    }
    diagnostics
}

fn check(path: &Path, signature: &'static Signature, function: &impl Spanned) -> Option<Diagnostic> {
    let ReturnType::Type(_, return_type) = &signature.output else {
        return None;
    };
    // Reads each `Result` at each depth of the type, such as the `Result` in `impl Future<Output = Result<T, E>>`.
    let has_other_error = Node::of_type(return_type)
        .iter()
        .filter_map(|node| if let Node::Path(used) = node { Some(&used.segments) } else { None })
        .flatten()
        .filter(|segment| segment.ident == "Result")
        .any(|result| {
            // An alias such as `fmt::Result` or `io::Result<T>` hides the error type.
            let PathArguments::AngleBracketed(generics) = &result.arguments else {
                return true;
            };
            let Some(GenericArgument::Type(Type::Path(error))) = generics.args.last() else {
                return true;
            };
            let is_exception = error.path.segments.last().is_some_and(|name| name.ident == "Exception" && name.arguments.is_empty());
            generics.args.len() != 2 || !is_exception
        });
    if !has_other_error {
        return None;
    }
    // `span` reads each token of the function, so only a function with an error gets one.
    let start = function.span().start();
    Some(Diagnostic::ian_lint(
        path,
        start.line as u32,
        start.column as u32 + 1,
        RULE,
        format!("`{}` does not return `Result<T, Exception>`.", signature.ident),
        "Return `Result<T, Exception>`.",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::lint::shared_rules::rs::tests::with_source;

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
        assert!(with_source(Path::new("src/tube.rs"), source, diagnose).is_empty());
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
        let found = with_source(Path::new("src/tube.rs"), source, diagnose);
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
        let lines: Vec<_> = with_source(Path::new("src/tube.rs"), source, diagnose).into_iter().map(|item| item.line).collect();
        assert_eq!(lines, [3, 10, 14]);
    }

    #[test]
    fn a_result_alias_with_no_type_argument_fails() {
        let source = "\
fn show() -> fmt::Result {
    Ok(())
}
";
        let found = with_source(Path::new("src/tube.rs"), source, diagnose);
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
        assert_eq!(with_source(Path::new("src/tube.rs"), source, diagnose).len(), 1);
    }
}
