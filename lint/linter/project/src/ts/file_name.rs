use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::path::Place;
use ian_lint_core::file::ts::TsFile;
use ian_lint_shared_rules::ts::file_name;

/// The shared rule, with the names that the structure of a project gives:
///
/// - A file below `util/ajax/api` or `util/ajax/view` has a `snake_case` name, because it has the name of a Rust file.
/// - `module-shape` gives the name of the folder of a module, and `component-folder` gives the name of the export of
///   the `index.tsx` of a page.
/// - A folder directly in `i18n` has the name of a locale, such as `zh-Hans`.
pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let place = Place::new(path);
    let parts = place.parts();
    let Some((&name, folders)) = parts.split_last() else { return Vec::new() };
    let stem = name.split('.').next().unwrap_or(name);
    if let ["util", "ajax", "api" | "view", ..] = folders
        && path.starts_with("src")
    {
        if is_snake(stem) {
            return Vec::new();
        }
        let problem = format!("The file name `{stem}` is not `snake_case`.");
        let fix = "Give the file the name of the Rust file that it copies.";
        return vec![Diagnostic::ian_lint(path, 1, 1, file_name::RULE, problem, fix)];
    }
    let folder = folders.last().copied().unwrap_or_default();
    let is_page_folder = folder == "Main" || folder.starts_with(|first: char| first.is_ascii_lowercase());
    let has_other_rule = match folders {
        ["module" | "i18n", _] => stem == "index",
        ["page", ..] => name == "index.tsx" && is_page_folder,
        _ => false,
    };
    if has_other_rule { Vec::new() } else { file_name::diagnose(path, file) }
}

fn is_snake(name: &str) -> bool {
    name.starts_with(|first: char| first.is_ascii_lowercase()) && name.split('_').all(|word| !word.is_empty() && word.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()))
}
