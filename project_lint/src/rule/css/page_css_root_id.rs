// The root selector is {head}, not `#{page}-page`.
// Use `#{page}-page` as the root selector, and put the id on the outermost tag of the page.
// Why a lint rule: The id of the page is the root of each CSS file of the page, so a style of one page cannot change a different page.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::css::CssFile;
use crate::file::css::head::SelectorHead;
use crate::file::place::PackageRelativePath;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "page-css-root-id",
    reason: Some("The id of the page is the root of each CSS file of the page, so a style of one page cannot change a different page."),
};

/// The name of the root page: the files directly in `page` and in its folders that are not pages.
const ROOT_PAGE: &str = "main";

pub fn diagnose(path: &Path, file: &CssFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = PackageRelativePath::new(path, srcs);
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
    let Some(root) = file.selectors.first() else {
        return Vec::new();
    };
    if matches!(&root.head, SelectorHead::Id(name) if *name == id) {
        return Vec::new();
    }
    vec![Diagnostic::ian_project_lint(
        path,
        root.line,
        root.column,
        RULE,
        format!("The root selector is {}, not `#{id}`.", root.head),
        format!("Use `#{id}` as the root selector, and put the id on the outermost tag of the page."),
    )]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problems(path: &str, css: &str) -> Vec<(u32, String)> {
        let file = CssFile::parse(css).expect("the source is parsed");
        let found = diagnose(Path::new(path), &file, &[PathBuf::from("web/src")]);
        found.into_iter().map(|item| (item.line, item.problem)).collect()
    }

    #[test]
    fn a_page_css_file_with_the_id_of_its_page_passes() {
        let cases = [
            ("web/src/page/login/Main/index.css", "#login-page {\n    .form {}\n}\n"),
            ("web/src/page/login/Main/Form/index.css", "#login-page .form {}\n"),
            ("web/src/page/user-layout/policy-review/client-detail/Main/Dialog/index.css", "#client-detail-page {}\n"),
            ("web/src/page/user-layout/home/index.css", "#home-page {}\n"),
            ("web/src/page/Main/Toast/index.css", "#main-page {}\n"),
            ("web/src/page/index.css", "#main-page {}\n"),
            ("web/src/page/login/Main/index.css", ""),
            ("web/src/component/Button/index.css", ".g-button {}\n"),
            ("web/src/index.css", "body {}\n"),
        ];
        for (path, css) in cases {
            assert!(problems(path, css).is_empty(), "{path}");
        }
    }

    #[test]
    fn a_page_css_file_with_a_different_root_selector_fails() {
        let cases = [
            (
                "web/src/page/login/Main/Form/index.css",
                ".login-page-form {}\n",
                "The root selector is `.login-page-form`, not `#login-page`.",
            ),
            (
                "web/src/page/user-layout/home/index.css",
                "\n#user-layout-page {}\n",
                "The root selector is `#user-layout-page`, not `#home-page`.",
            ),
            ("web/src/page/Main/Toast/index.css", "div {}\n", "The root selector is a tag selector, not `#main-page`."),
        ];
        for (path, css, wanted) in cases {
            let found = problems(path, css);
            assert_eq!(found.iter().map(|(_, problem)| problem.as_str()).collect::<Vec<_>>(), [wanted], "{path}");
        }
        assert_eq!(problems("web/src/page/user-layout/home/index.css", "\n#user-layout-page {}\n").first().map(|(line, _)| *line), Some(2));
    }
}
