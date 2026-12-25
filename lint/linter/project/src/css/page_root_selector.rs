use std::ffi::OsStr;
use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::case::Case;
use ian_lint_core::file::css::CssFile;
use ian_lint_core::file::css::head::Head;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "page-root-selector",
    reason: Some("A style of one page cannot change a different page."),
};

pub fn diagnose(path: &Path, file: &CssFile) -> Vec<Diagnostic> {
    let Ok(page_path) = path.strip_prefix("src/page") else { return Vec::new() };
    let Some(root) = file.root() else { return Vec::new() };
    let name = root_name(page_path);
    if root.head == name {
        return Vec::new();
    }
    let problem = format!("The root selector is {}, not {name}.", root.head);
    let fix = format!("Use {name} as the root selector, and as the name of the root tag of `index.tsx`.");
    vec![Diagnostic::ian_lint(path, root.line, root.column, RULE, problem, fix)]
}

/// The root selector of a CSS file in `src/page`, from the folders of the file.
///
/// `login/Main` and `login` give `#login-page`, `login/Main/Form` gives `.login-page-form`, and `user/home/Main/Form`
/// gives `.user-home-page-form`. The name of the root page, the files with no page folder, is `main`.
fn root_name(page_path: &Path) -> Head {
    let folders: Vec<_> = page_path.parent().into_iter().flatten().filter_map(OsStr::to_str).collect();
    let page_count = folders.iter().take_while(|folder| folder.starts_with(|first: char| first.is_ascii_lowercase())).count();
    let (pages, components) = folders.split_at(page_count);
    let page = if pages.is_empty() { "main".to_owned() } else { pages.join("-") };
    let components = components.strip_prefix(&["Main"]).unwrap_or(components);
    if components.is_empty() {
        return Head::Id(format!("{page}-page"));
    }
    let component = Case::Kebab.convert(&components.join("-"));
    Head::Class(format!("{page}-page-{component}"))
}
