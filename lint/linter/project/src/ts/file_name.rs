use std::ffi::OsStr;
use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::case::Case;
use ian_lint_core::file::path::PathExt;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "file-name",
    reason: Some("A reader finds an export by its file name."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let parts: Vec<_> = path.iter().filter_map(OsStr::to_str).collect();
    let Some((&name, folders)) = parts.split_last() else { return Vec::new() };
    let stem = name.split('.').next().unwrap_or(name);
    if let ["src", "util", "ajax", "api" | "view", ..] = folders {
        if is_snake(stem) {
            return Vec::new();
        }
        let problem = format!("The file name `{stem}` is not `snake_case`.");
        let fix = "Give the file the name of the Rust file that it copies.";
        return vec![Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix)];
    }
    let folder = folders.last().copied().unwrap_or_default();
    let is_page_folder = folder == "Main" || folder.starts_with(|first: char| first.is_ascii_lowercase());
    let has_other_rule = match folders {
        ["src", "module" | "i18n", _] => stem == "index",
        ["src", "page", ..] => name == "index.tsx" && is_page_folder,
        _ => false,
    };
    if has_other_rule { Vec::new() } else { diagnose_export(path, file) }
}

fn is_snake(name: &str) -> bool {
    name.starts_with(|first: char| first.is_ascii_lowercase()) && name.split('_').all(|word| !word.is_empty() && word.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()))
}

fn diagnose_export(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let Some(name) = path.name() else { return Vec::new() };
    let Some((stem, _)) = name.split_once('.') else { return Vec::new() };
    let Some(folder) = path.parent().and_then(PathExt::name) else {
        return Vec::new();
    };
    let (kind, current) = if stem == "index" { ("folder", folder) } else { ("file", stem) };

    let (expected, problem) = if let Some(export) = file.only_export() {
        (export.to_owned(), format!("The file exports only `{export}`, but the {kind} name is `{current}`."))
    } else if let Some(component) = file.only_component() {
        (component.to_owned(), format!("The file exports only one component, `{component}`, but the {kind} name is `{current}`."))
    } else {
        (
            Case::Kebab.convert(current),
            format!("The {kind} name `{current}` is not `kebab-case`, and the file does not export only one class, function or component."),
        )
    };

    if current == expected {
        return Vec::new();
    }
    let fix = format!("Rename the {kind} to `{expected}`, and update the imports.");
    vec![Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix)]
}
