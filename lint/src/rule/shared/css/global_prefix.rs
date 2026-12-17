use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::css::CssFile;
use crate::file::css::head::Head;
use crate::file::place::Place;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "global-prefix",
    reason: Some("A common component class without the `g-` prefix can have the name of a page class."),
};

pub fn diagnose(path: &Path, file: &CssFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if !path.ends_with("index.css") || !Place::new(path, srcs).in_folder("component") {
        return Vec::new();
    }
    let Some(root) = file.selectors.first() else { return Vec::new() };
    if let Head::Class(name) = &root.head
        && name.starts_with("g-")
    {
        return Vec::new();
    }
    vec![Diagnostic::ian_lint(
        path,
        root.line,
        root.column,
        RULE,
        format!("The root selector is {}, not a `g-` class name. All components in `src/component` have this prefix.", root.head),
        "Use a class name with the `g-` prefix as the root selector in this file and on the outermost tag in `index.tsx`.".to_owned(),
    )]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::shared::css::tests::{BUTTON, FOOTER, check};

    #[test]
    fn global_prefix_applies_only_to_src_component() {
        assert!(check(BUTTON, &RULE, ".g-button { color: red; }").is_empty());
        assert!(check(FOOTER, &RULE, ".main-footer { color: red; }").is_empty());

        assert_eq!(check(BUTTON, &RULE, ".button { color: red; }").len(), 1);
        assert_eq!(check(BUTTON, &RULE, "#g-button { color: red; }").len(), 1);
        assert_eq!(check(BUTTON, &RULE, "div.g-button { color: red; }").len(), 1);
    }

    #[test]
    fn ignore_comment_stops_the_rule_on_the_next_line() {
        let css = "/* ian-lint-ignore global-prefix: the library needs this name */\n.button { color: red; }";
        assert!(check(BUTTON, &RULE, css).is_empty());

        let other_rule_css = "/* ian-lint-ignore single-root-selector: a different rule */\n.button { color: red; }";
        assert_eq!(check(BUTTON, &RULE, other_rule_css).len(), 1);
    }
}
