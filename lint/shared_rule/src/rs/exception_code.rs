use std::path::Path;

use syn::Expr;
use syn::ExprLit;
use syn::Lit;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file::rs::exception_call::ExceptionCall;
use ian_lint_core::file::rs::position::SpannedExt as _;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "exception-code",
    reason: Some("The error code is a constant."),
};

pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    file.nodes
        .iter()
        .filter_map(|node| {
            let Expr::Lit(ExprLit { lit: Lit::Str(code), .. }) = ExceptionCall::of_node(node)?.code? else {
                return None;
            };
            let (line, column) = code.position();
            Some(Diagnostic::ian_lint(
                path,
                line,
                column,
                RULE,
                "The error code in `exception!` is a string literal.",
                "Pass a constant for the error code.",
            ))
        })
        .collect()
}
