use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

use crate::file::path::FePathExt as _;

pub const RULE: Rule = Rule {
    id: "page-main-folder",
    reason: Some("Each page has its components in `Main`, so a reader finds the component of a page at the same path in each page."),
};

pub fn diagnose(path: &Path, _file: &TsFile) -> Vec<Diagnostic> {
    if path.extension().is_none_or(|extension| extension != "tsx") {
        return Vec::new();
    }
    let Some(page) = path.page() else { return Vec::new() };
    let Ok(relative) = path.strip_prefix(page) else { return Vec::new() };
    if relative.starts_with("Main") || relative == Path::new("Main.tsx") {
        return Vec::new();
    }
    let problem = format!("The component file is not in the `Main` of the page `{}`.", page.display());
    let fix = format!("Move the file to `{}`. The component of the page is `Main/index.tsx` or `Main.tsx`.", page.join("Main").display());
    vec![Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix)]
}
