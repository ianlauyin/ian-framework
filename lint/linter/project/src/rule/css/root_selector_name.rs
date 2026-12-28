use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::case::Case;
use ian_lint_core::file::css::CssFile;
use ian_lint_core::file::css::head::Head;
use ian_lint_core::lint::rule::Rule;

use crate::file::css::CssFileExt as _;
use crate::file::path::FePathExt as _;

pub const RULE: Rule = Rule {
    id: "root-selector-name",
    reason: Some("The folder gives the name of the root selector, so a style of one page or component cannot change a different one."),
};

pub fn diagnose(path: &Path, file: &CssFile) -> Vec<Diagnostic> {
    let Some(root) = file.root() else { return Vec::new() };
    let (problem, fix) = if let Some(name) = page_root_name(path) {
        if root.head == name {
            return Vec::new();
        }
        (
            format!("The root selector is {}, not {name}.", root.head),
            format!("Use {name} as the root selector, and as the name of the root tag of `index.tsx`."),
        )
    } else if path.starts_with("src/component") && path.ends_with("index.css") {
        if matches!(&root.head, Head::Class(name) if name.starts_with("g-")) {
            return Vec::new();
        }
        (
            format!("The root selector is {}, not a `g-` class name.", root.head),
            "Give the root selector and the outermost tag in `index.tsx` a `g-` class name.".to_owned(),
        )
    } else {
        return Vec::new();
    };
    vec![Diagnostic::ian_lint(path, root.line, root.column, RULE, problem, fix)]
}

/// The root selector of a CSS file in `src/page`, from the page folder and the component folders of the file.
///
/// `login/Main` and `login` give `#login-page`, `login/Main/Form` gives `.login-page-form`, and `user/home/Main/Form`
/// gives `.home-page-form`. The name of the root page, the files with no page folder, is `main`.
///
/// `None` for a file outside `src/page`.
fn page_root_name(path: &Path) -> Option<Head> {
    let page_folder = path.page()?;
    let page = page_folder
        .strip_prefix("src/page")
        .ok()?
        .file_name()
        .map_or_else(|| "main".to_owned(), |name| name.to_string_lossy().into_owned());
    let components: Vec<String> = path.parent()?.strip_prefix(page_folder).ok()?.iter().map(|folder| folder.to_string_lossy().into_owned()).collect();
    let components = components.strip_prefix(&["Main".to_owned()]).unwrap_or(&components);
    if components.is_empty() {
        return Some(Head::Id(format!("{page}-page")));
    }
    let component = Case::Kebab.convert(&components.join("-"));
    Some(Head::Class(format!("{page}-page-{component}")))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::page_root_name;

    #[test]
    fn page_root_name_is_from_the_page_folders_and_the_component_folders() {
        let cases = [
            ("login/index.css", "`#login-page`"),
            ("login/Main/index.css", "`#login-page`"),
            ("login/Main/Form/index.css", "`.login-page-form`"),
            ("login/LoginForm/index.css", "`.login-page-login-form`"),
            ("user/home/Main/Form/index.css", "`.home-page-form`"),
            ("index.css", "`#main-page`"),
            ("Main/Form/index.css", "`.main-page-form`"),
        ];
        for (path, name) in cases {
            let name_of_path = page_root_name(&Path::new("src/page").join(path)).map(|head| head.to_string());
            assert_eq!(name_of_path.as_deref(), Some(name), "{path}");
        }
        assert!(page_root_name(Path::new("src/component/Form/index.css")).is_none());
    }
}
