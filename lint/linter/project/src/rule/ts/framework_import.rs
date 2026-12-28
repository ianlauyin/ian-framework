use std::path::Path;

use oxc_ast::ast::ImportDeclarationSpecifier;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "framework-import",
    reason: Some("`ajax-backend-sync` compares a request with the backend only when the call is in `util/ajax/api`. A file in `component` gets its data through props, so each page can use it."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let imports = file.imports().filter(|(import, from)| *from == "ian-framework-fe" && !import.import_kind.is_type());
    let mut diagnostics = Vec::new();
    for specifier in imports.flat_map(|(import, _)| import.specifiers.iter().flatten()) {
        let ImportDeclarationSpecifier::ImportSpecifier(name) = specifier else { continue };
        if name.import_kind.is_type() {
            continue;
        }
        let imported = name.imported.name();
        let (line, column) = file.position(name.span.start);
        if matches!(imported.as_str(), "ajax" | "upload") && !path.starts_with("src/util/ajax/api") {
            let problem = format!("A file outside `util/ajax/api` imports `{imported}` from `ian-framework-fe`.");
            let fix = "Move the call to a function in `util/ajax/api`, and call that function in the `index.ts` of a module.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
        if imported == "moduleState" && path.starts_with("src/component") {
            let problem = "A file in `component` imports `moduleState` from `ian-framework-fe`.";
            let fix = "Read the module state in the page, and pass the value to the component as a prop.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    }
    diagnostics
}
