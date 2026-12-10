// `{selector}` is not a nested selector.
// Use a class, an id, a `&` suffix, or a `>`, `+`, or `~` combinator.
// Why a lint rule: A nested rule names a child by class or id, extends the parent with `&`, or uses a `>`, `+`, or `~` combinator. `&:where(&)` is not a nested selector.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::css::CssFile;
use crate::file::css::parse::{Item, Kind};
use crate::file::css::selector::{is_css_ws_char, selectors};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "selector-nested-pattern",
    reason: "A nested rule names a child by class or id, extends the parent with `&`, or uses a `>`, `+`, or `~` combinator. `&:where(&)` is not a nested selector.",
};

pub fn diagnose(path: &Path, file: &CssFile, _srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    walk(&file.items, false, path, file, &mut diagnostics);
    diagnostics
}

fn is_nested_selector(selector: &str) -> bool {
    let mut chars = selector.chars();
    match chars.next() {
        Some('>' | '+' | '~') => skip_ws_then_non_ws(chars),
        Some('#' | '.') => chars.next().is_some_and(|char| !is_pattern_ws(char)),
        Some('&') => is_ampersand(&selector['&'.len_utf8()..]),
        _ => false,
    }
}

fn is_ampersand(rest: &str) -> bool {
    if is_where_only_parent(rest) {
        return false;
    }
    let mut chars = rest.chars();
    match chars.next() {
        Some(char) if !is_pattern_ws(char) => true,
        Some(_) => {
            let mut chars = rest.chars().skip_while(|char| is_pattern_ws(*char));
            matches!(chars.next(), Some('>' | '+' | '~')) && skip_ws_then_non_ws(chars)
        }
        None => false,
    }
}

fn is_where_only_parent(rest: &str) -> bool {
    let Some(rest) = rest.strip_prefix(":where(") else {
        return false;
    };
    let rest = rest.trim_start_matches(is_pattern_ws);
    let Some(rest) = rest.strip_prefix('&') else {
        return false;
    };
    rest.trim_start_matches(is_pattern_ws).starts_with(')')
}

fn skip_ws_then_non_ws(mut chars: impl Iterator<Item = char>) -> bool {
    chars.any(|char| !is_pattern_ws(char))
}

const fn is_pattern_ws(char: char) -> bool {
    char.is_whitespace()
}

fn walk(
    items: &[Item],
    parent_is_rule: bool,
    path: &Path,
    file: &CssFile,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for item in items {
        match &item.kind {
            Kind::Rule {
                selector_end,
                children,
            } => {
                if parent_is_rule {
                    diagnose_selector(item.start, *selector_end, path, file, diagnostics);
                }
                walk(children, true, path, file, diagnostics);
            }
            Kind::AtRule { children, .. } => walk(children, false, path, file, diagnostics),
            Kind::Comment | Kind::Declaration => {}
        }
    }
}

fn diagnose_selector(
    start: u32,
    selector_end: u32,
    path: &Path,
    file: &CssFile,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let raw = &file.source[start as usize..selector_end as usize];
    let selector = raw.trim_end_matches(is_css_ws_char);
    for (offset, text) in selectors(selector) {
        if is_nested_selector(text) {
            continue;
        }
        let (line, column) = file.position(start + offset as u32);
        diagnostics.push(Diagnostic::new(
            path,
            line,
            column,
            RULE,
            format!("`{text}` is not a nested selector."),
            "Use a class, an id, a `&` suffix, or a `>`, `+`, or `~` combinator.",
        ));
    }
}
