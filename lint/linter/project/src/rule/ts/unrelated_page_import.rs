use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

use crate::file::path::FePathExt as _;
use crate::file::ts::TsFileExt as _;

pub const RULE: Rule = Rule {
    id: "unrelated-page-import",
    reason: Some("A change in one page must not break an unrelated page."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let Some(page) = path.page() else { return Vec::new() };
    let mut diagnostics = Vec::new();
    for (_, source) in file.import_sources() {
        let import_path = file.string(source);
        let Some(target) = path.import_target(import_path) else { continue };
        let Some(target_page) = target.page() else { continue };
        let is_same_or_parent = page.starts_with(target_page);
        let is_child = target_page.starts_with(page);
        if is_same_or_parent || is_child {
            continue;
        }
        let (line, column) = file.position(source.span.start);
        let problem = format!("`{import_path}` is in a page that is not a parent or a child of this page.");
        let fix = "Move the shared code to a common parent page, `component/`, or `util/`.";
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}
