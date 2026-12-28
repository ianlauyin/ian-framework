use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

use crate::file::path::FePathExt as _;
use crate::file::ts::TsFileExt as _;

pub const RULE: Rule = Rule {
    id: "ajax-import",
    reason: Some("Only a module calls the API, so the data of the API has one owner."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") || path.module_of_index().is_some() {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for (is_type, source) in file.import_sources() {
        if is_type {
            continue;
        }
        let import_path = file.string(source);
        let Some(target) = path.import_target(import_path) else { continue };
        if !target.starts_with("src/util/ajax/api") {
            continue;
        }
        let (line, column) = file.position(source.span.start);
        let problem = format!("`{import_path}` imports a value of a service file outside the `index.ts` of a module.");
        let fix = "Call the ajax function in a module, and call the module from the page. Import only a type with `import type`.";
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}
