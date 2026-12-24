use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::case::Case;
use ian_lint_core::file::path::PathExt as _;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "file-name",
    reason: Some("A reader finds an export by its file name."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let Some((stem, _)) = path.name().and_then(|name| name.split_once('.')) else {
        return Vec::new();
    };

    let (expected, problem) = if let Some(export) = file.only_export() {
        (export.to_owned(), format!("The file exports only `{export}`, but the file name is `{stem}`."))
    } else if let Some(component) = file.only_component() {
        (component.to_owned(), format!("The file exports only one component, `{component}`, but the file name is `{stem}`."))
    } else {
        (
            Case::Kebab.convert(stem),
            format!("The file name `{stem}` is not `kebab-case`, and the file does not export only one class, function or component."),
        )
    };

    if stem == expected {
        return Vec::new();
    }
    let fix = format!("Rename the file to `{expected}`, and update the imports.");
    vec![Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix)]
}
