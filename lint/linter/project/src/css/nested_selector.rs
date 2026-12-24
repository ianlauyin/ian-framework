use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::css::CssFile;
use ian_lint_core::file::css::head::AfterParent;
use ian_lint_core::file::css::head::Head;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "nested-selector",
    reason: Some("One form for each relation to the parent. A bare `:hover` selects the descendants, not the parent."),
};

pub fn diagnose(path: &Path, file: &CssFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for selector in file.selectors.iter().filter(|selector| selector.depth > 0) {
        let (problem, fix) = match &selector.head {
            Head::Id(_) | Head::Class(_) | Head::Combinator | Head::Parent(None | Some(AfterParent::Compound | AfterParent::Combinator)) => continue,
            Head::Parent(Some(AfterParent::Same)) => ("`&:where(&)` is the same as `&`.", "Write `&`."),
            Head::Parent(Some(AfterParent::DescendantName)) => ("`& ` is not necessary before a descendant.", "Remove `& `."),
            Head::Parent(Some(AfterParent::DescendantTag)) => ("`& ` selects each descendant tag.", "Change `& ` to `> ` for a child, or give the tag a class name."),
            Head::SelectorList | Head::Pseudo => ("A bare `:` selector selects the descendants, not the parent.", "Add `&` before the `:`."),
            Head::Tag => (
                "A bare tag or attribute selector selects each descendant that matches.",
                "Add `> ` before it for a child, or give the tag a class name.",
            ),
        };
        diagnostics.push(Diagnostic::ian_lint(path, selector.line, selector.column, RULE, problem, fix));
    }
    diagnostics
}
