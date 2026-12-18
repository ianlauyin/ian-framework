use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::css::CssFile;
use crate::file::css::head::{ParentRelation, SelectorHead};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "nested-selector-form",
    reason: Some("A nested selector in one form shows if it styles the parent, a child or a descendant, and a bare `:hover` or tag does not select what it seems to."),
};

pub fn diagnose(path: &Path, file: &CssFile, _srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for selector in file.selectors.iter().filter(|selector| selector.nested) {
        if let Some((problem, fix)) = error(&selector.head) {
            diagnostics.push(Diagnostic::ian_project_lint(path, selector.line, selector.column, RULE, problem, fix));
        }
    }
    diagnostics
}

const fn error(head: &SelectorHead) -> Option<(&'static str, &'static str)> {
    match head {
        SelectorHead::Id(_) | SelectorHead::Class(_) | SelectorHead::Combinator | SelectorHead::Parent(ParentRelation::Ok) => None,
        SelectorHead::Parent(ParentRelation::Same) => Some(("`&:where(&)` is the same as `&`.", "Write `&`.")),
        SelectorHead::Pseudo => Some((
            "A nested selector that starts with `:` selects each descendant that matches it, not the parent.",
            "Add `&` before the `:`.",
        )),
        SelectorHead::Tag => Some((
            "The selector does not start with a class name, an id, a combinator or `&`.",
            "Add `> ` before it for a child, or give the tag a class name.",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::css::tests::{FOOTER, check};

    #[test]
    fn nested_selector_accepts_the_three_forms() {
        let css = "
.main-footer {
    > .a, + .b, ~ li, .c span, #d {
        color: red;
    }

    &, &.active, &:hover, &::before, &-suffix, &[open], & > .e, &:where(.f), &:is(.g, .h), & .j, & div {
        color: red;
    }

    @media (width <= 480px) {
        .i {
            color: red;
        }
    }
}

@keyframes main-footer-fade {
    from { opacity: 0; }
}
";
        assert!(check(FOOTER, &RULE, css).is_empty());
    }

    #[test]
    fn nested_selector_reports_each_wrong_form() {
        let css = "
.main-footer {
    color: red;

    :hover, div, [type] {
        color: red;
    }

    &:where( & ) {
        color: red;
    }
}
";
        let errors = check(FOOTER, &RULE, css);
        assert_eq!(errors.len(), 4, "{errors:#?}");
        assert!(errors[0].contains(":5 ") && errors[0].contains("Add `&` before the `:`."));
        assert!(errors[1].contains("Add `> ` before it for a child"));
        assert!(errors[2].contains("Add `> ` before it for a child"));
        assert!(errors[3].contains(":9 ") && errors[3].contains("Write `&`."));
    }

    #[test]
    fn top_level_selector_is_not_a_nested_selector() {
        assert!(check(FOOTER, &RULE, "div { color: red; }").is_empty());
    }
}
