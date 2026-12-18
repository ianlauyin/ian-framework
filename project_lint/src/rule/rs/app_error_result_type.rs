// `{name}` does not return `Result<T, AppError>`.
// Return `Result<T, AppError>`.
// Why a lint rule: A failure is an `AppError`. A trait impl keeps the trait's error type.

use std::path::{Path, PathBuf};

use syn::spanned::Spanned as _;
use syn::visit::Visit;
use syn::{GenericArgument, ImplItem, Item, PathArguments, PathSegment, ReturnType, TraitItem, Type, TypeGroup, TypeParen, visit};

use crate::diagnostic::Diagnostic;
use crate::file::place::PackageRelativePath;
use crate::file::rs::{ParsedRustFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "app-error-result-type",
    reason: Some("A failure is an `AppError`. A trait impl keeps the trait's error type."),
};

pub fn diagnose(path: &Path, file: &ParsedRustFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if PackageRelativePath::new(path, srcs).in_folder("tests") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    scan_and_parse(&file.ast.items, path, &mut diagnostics);
    diagnostics
}

fn scan_and_parse(items: &[Item], path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    for item in items {
        if let Item::Fn(function) = item {
            report_return(&function.sig.output, &function.sig.ident.to_string(), function.span(), path, diagnostics);
        } else if let Item::Impl(block) = item
            && block.trait_.is_none()
        {
            for impl_item in &block.items {
                let ImplItem::Fn(method) = impl_item else {
                    continue;
                };
                report_return(&method.sig.output, &method.sig.ident.to_string(), method.span(), path, diagnostics);
            }
        } else if let Item::Trait(definition) = item {
            for trait_item in &definition.items {
                let TraitItem::Fn(method) = trait_item else {
                    continue;
                };
                report_return(&method.sig.output, &method.sig.ident.to_string(), method.span(), path, diagnostics);
            }
        } else if let Item::Mod(module) = item
            && let Some((_, nested)) = &module.content
        {
            scan_and_parse(nested, path, diagnostics);
        }
    }
}

fn report_return(output: &ReturnType, name: &str, span: proc_macro2::Span, path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    let ReturnType::Type(_, ty) = output else {
        return;
    };
    let mut results = Results { all_return_exception: true };
    results.visit_type(ty);
    if results.all_return_exception {
        return;
    }
    let (line, column) = position(span);
    diagnostics.push(Diagnostic::ian_project_lint(
        path,
        line,
        column,
        RULE,
        format!("`{name}` does not return `Result<T, AppError>`."),
        "Return `Result<T, AppError>`.",
    ));
}

/// Each `Result` at each depth of a type, such as the `Result` in `impl Future<Output = Result<T, E>>`.
struct Results {
    all_return_exception: bool,
}

impl Visit<'_> for Results {
    fn visit_path_segment(&mut self, segment: &PathSegment) {
        if segment.ident == "Result" && !returns_exception(segment) {
            self.all_return_exception = false;
        }
        visit::visit_path_segment(self, segment);
    }
}

fn returns_exception(result: &PathSegment) -> bool {
    let PathArguments::AngleBracketed(args) = &result.arguments else {
        return false;
    };
    let types: Vec<&Type> = args.args.iter().filter_map(|arg| if let GenericArgument::Type(ty) = arg { Some(ty) } else { None }).collect();
    matches!(types.as_slice(), [_, error] if is_exception(error))
}

fn is_exception(ty: &Type) -> bool {
    let Type::Path(path) = bare(ty) else {
        return false;
    };
    path.path.segments.last().is_some_and(|segment| segment.ident == "AppError" && segment.arguments.is_empty())
}

fn bare(ty: &Type) -> &Type {
    if let Type::Group(TypeGroup { elem, .. }) | Type::Paren(TypeParen { elem, .. }) = ty {
        bare(elem)
    } else {
        ty
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::rs::tests::with_source;
    use std::path::{Path, PathBuf};

    #[test]
    fn a_result_of_exception_passes() {
        let source = "\
fn read() -> Result<String, AppError> {
    Ok(String::new())
}

struct Tube;

impl Tube {
    fn load(&self) -> Result<(), crate::app_error::AppError> {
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
        assert!(with_source(Path::new("api/src/tube.rs"), source, &[], diagnose).is_empty());
    }

    #[test]
    fn a_result_with_another_error_in_a_test_file_passes() {
        let source = "\
fn read() -> Result<String, std::io::Error> {
    Ok(String::new())
}
";
        let srcs = [PathBuf::from("api/src")];
        assert!(with_source(Path::new("api/src/tests/tube.rs"), source, &srcs, diagnose).is_empty());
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
        let found = with_source(Path::new("api/src/tube.rs"), source, &[], diagnose);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].line, 1);
        assert_eq!(found[0].rule.id, "app-error-result-type");
        assert_eq!(found[0].problem, "`read` does not return `Result<T, AppError>`.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Return `Result<T, AppError>`.");
        assert_eq!(found[1].line, 8);
        assert_eq!(found[1].problem, "`load` does not return `Result<T, AppError>`.");
        assert!(found.iter().all(|item| item.fix.as_deref().unwrap_or_default() == found[0].fix.as_deref().unwrap_or_default()));
    }

    #[test]
    fn a_result_in_a_trait_method_and_in_a_type_is_checked() {
        let source = "\
trait Field {
    fn from_value(value: Option<String>) -> Result<Self, AppError>;
    fn parse(value: &str) -> Result<Self, String>;
}

fn load() -> impl Future<Output = Result<u8, AppError>> + Send {
    async { Ok(1) }
}

fn stream() -> Pin<Box<dyn Stream<Item = Result<Bytes, io::Error>> + Send>> {
    todo()
}

fn first() -> Option<Result<u8, &'static str>> {
    None
}
";
        let lines: Vec<_> = with_source(Path::new("api/src/tube.rs"), source, &[], diagnose).into_iter().map(|item| item.line).collect();
        assert_eq!(lines, [3, 10, 14]);
    }

    #[test]
    fn a_result_alias_with_no_type_argument_fails() {
        let source = "\
fn show() -> fmt::Result {
    Ok(())
}
";
        let found = with_source(Path::new("api/src/tube.rs"), source, &[], diagnose);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].problem, "`show` does not return `Result<T, AppError>`.");
    }
}
