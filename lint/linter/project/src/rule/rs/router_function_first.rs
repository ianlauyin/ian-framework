use std::path::Path;

use syn::Item;
use syn::Visibility;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file::rs::position::SpannedExt as _;
use ian_lint_core::lint::rule::Rule;

use crate::file::rs::RsFileExt as _;

pub const RULE: Rule = Rule {
    id: "router-function-first",
    reason: Some("A reader sees the routes of a feature before its handlers."),
};

pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    if path.parent() != Some(Path::new("src/router/api")) {
        return Vec::new();
    }
    let Some(first) = file.items().iter().find_map(|item| if let Item::Fn(function) = item { Some(function) } else { None }) else {
        return Vec::new();
    };
    let is_super = matches!(&first.vis, Visibility::Restricted(scope) if scope.in_token.is_none() && scope.path.is_ident("super"));
    if is_super && first.sig.asyncness.is_none() {
        return Vec::new();
    }
    let (line, column) = first.sig.ident.position();
    vec![Diagnostic::ian_lint(
        path,
        line,
        column,
        RULE,
        format!("The first function of the route file is `{}`, and it is not the `pub(super)` router function.", first.sig.ident),
        "Put the `pub(super)` function that makes the router before each other function of the file.",
    )]
}
