use std::path::Path;

use syn::GenericArgument;
use syn::PathArguments;
use syn::ReturnType;
use syn::Type;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file::rs::function::Parent;
use ian_lint_core::file::rs::node::Node;
use ian_lint_core::file::rs::position::SpannedExt as _;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "result-type",
    reason: Some("A failure is an `Exception`. A trait impl keeps the trait's error type."),
};

pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for function in file.functions() {
        if matches!(function.parent, Parent::Impl(block) if block.trait_.is_some()) {
            continue;
        }
        let ReturnType::Type(_, return_type) = &function.sig.output else { continue };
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
            continue;
        }
        // `span` reads each token of the function, so only a function with an error gets one.
        let (line, column) = function.item.position();
        diagnostics.push(Diagnostic::ian_lint(
            path,
            line,
            column,
            RULE,
            format!("`{}` does not return `Result<T, Exception>`.", function.sig.ident),
            "Return `Result<T, Exception>`.",
        ));
    }
    diagnostics
}
