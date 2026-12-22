use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::css::CssFile;
use ian_lint_core::file::css::head::Head;
use ian_lint_core::file::path::Place;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "page-css",
    reason: Some("The id of the page is the root of each CSS file of the page, so a style of one page cannot change a different page."),
};

/// The name of the root page: the files directly in `page` and in its folders that are not pages.
const ROOT_PAGE: &str = "main";

pub fn diagnose(path: &Path, file: &CssFile) -> Vec<Diagnostic> {
    let place = Place::new(path);
    let parts = place.parts();
    let Some((_, ["page", folders @ ..])) = parts.split_last() else {
        return Vec::new();
    };
    // A page is a folder with a name that starts with a lowercase letter, with only pages between it and `page`.
    let page = folders
        .iter()
        .take_while(|name| name.starts_with(|first: char| first.is_ascii_lowercase()))
        .last()
        .copied()
        .unwrap_or(ROOT_PAGE);
    let id = format!("{page}-page");
    let Some(root) = file.root() else {
        return Vec::new();
    };
    if matches!(&root.head, Head::Id(name) if *name == id) {
        return Vec::new();
    }
    vec![Diagnostic::ian_lint(
        path,
        root.line,
        root.column,
        RULE,
        format!("The root selector is {}, not `#{id}`.", root.head),
        format!("Use `#{id}` as the root selector, and put the id on the outermost tag of the page."),
    )]
}
