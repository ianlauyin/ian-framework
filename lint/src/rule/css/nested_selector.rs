use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::css::CssFile;
use crate::file::css::head::{Head, ParentRelation};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "nested-selector",
    reason: Some("A nested selector in one form shows if it styles the parent, a child or a descendant, and a bare `:hover` or tag does not select what it seems to."),
};

pub fn diagnose(path: &Path, file: &CssFile, _srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for selector in file.selectors.iter().filter(|selector| selector.nested) {
        if let Some((problem, fix)) = error(&selector.head) {
            diagnostics.push(Diagnostic::ian_lint(path, selector.line, selector.column, RULE, problem, fix));
        }
    }
    diagnostics
}

const fn error(head: &Head) -> Option<(&'static str, &'static str)> {
    match head {
        Head::Id(_) | Head::Class(_) | Head::Combinator | Head::Parent(ParentRelation::Ok) => None,
        Head::Parent(ParentRelation::Same) => Some(("`&:where(&)` is the same as `&`.", "Write `&`.")),
        Head::Parent(ParentRelation::DescendantName) => Some(("The selector starts with `& ` for a descendant.", "Remove `& `.")),
        Head::Parent(ParentRelation::DescendantTag) => Some(("The selector starts with `& ` for a descendant tag.", "Change `& ` to `> ` for a child, or give the tag a class name.")),
        Head::Pseudo => Some((
            "A nested selector that starts with `:` selects each descendant that matches it, not the parent.",
            "Add `&` before the `:`.",
        )),
        Head::Tag => Some((
            "The selector does not start with a class name, an id, a combinator or `&`.",
            "Add `> ` before it for a child, or give the tag a class name.",
        )),
    }
}
