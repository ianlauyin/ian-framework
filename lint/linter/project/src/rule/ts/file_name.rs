use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::case::Case;
use ian_lint_core::file::path::PathExt as _;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "file-name",
    reason: Some("A reader finds a component, a class or a function by its file name."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let Some(stem) = path.stem() else {
        return Vec::new();
    };
    // `ajax-backend-sync` gives the name of an ajax file.
    if !path.starts_with("src") || stem == "index" || path.starts_with("src/util/ajax") {
        return Vec::new();
    }

    let mut diagnostics = Vec::new();
    let components: Vec<_> = file.exported_components().filter_map(|component| Some(component.name()?.as_str())).collect();
    if !components.is_empty() {
        if !components.contains(&stem) {
            let problem = format!("The file exports a component, but not a component with the name `{stem}`.");
            let fix = "Rename the file to the name of its main component, and update the imports.";
            diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
        }
    } else if let Some(export) = file.only_export() {
        if stem != export {
            let problem = format!("The file exports only `{export}`, but the file name is `{stem}`.");
            let fix = format!("Rename the file to `{export}`, and update the imports.");
            diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
        }
    } else if !Case::Kebab.matches(stem) {
        let problem = format!("The file name `{stem}` is not `kebab-case`. Only a file that exports a component, or only one class or function, has the name of that export.");
        let fix = format!("Rename the file to `{}`, and update the imports.", Case::Kebab.convert(stem));
        diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
    }
    diagnostics
}
