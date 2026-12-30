use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

use crate::file::path::FePathExt as _;
use crate::file::ts::TsFileExt as _;

pub const RULE: Rule = Rule {
    id: "ajax-folder",
    reason: Some("The folder `util/ajax` has the full contract with the backend. The cross rules compare only its files, so a type from a different place is not compared."),
};

const AJAX_FOLDER: &str = "src/util/ajax";

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let Ok(path_in_ajax) = path.strip_prefix(AJAX_FOLDER) else { return Vec::new() };
    let mut diagnostics = Vec::new();
    let is_in_folder = ["api", "view"].iter().any(|folder| path_in_ajax.starts_with(folder));
    let is_known_file = ["error-message.ts", "shared-type.ts"].iter().any(|name| path_in_ajax == Path::new(name));
    if !is_in_folder && !is_known_file {
        let problem = format!("`util/ajax` must not have the file `{}`.", path_in_ajax.display());
        let fix = "Put a type of one route file in `util/ajax/api`, a type of a backend view in `util/ajax/view`, and a different backend type in `util/ajax/shared-type.ts`. Move other code out of `util/ajax`.";
        diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
    }
    for (_, source) in file.import_sources() {
        let import_path = file.string(source);
        if import_path == "ian-framework-fe" || path.import_target(import_path).is_some_and(|target| target.starts_with(AJAX_FOLDER)) {
            continue;
        }
        let (line, column) = file.position(source.span.start);
        let problem = format!("A file in `util/ajax` must not import from `{import_path}`.");
        let fix = "Import only from `util/ajax` and `ian-framework-fe`. Move a backend type into `util/ajax`, and move code that needs a different import out of it.";
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}
