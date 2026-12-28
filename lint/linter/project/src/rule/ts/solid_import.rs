use std::path::Path;

use oxc_ast::ast::ImportDeclarationSpecifier;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "solid-import",
    reason: Some("Only a page or a module has shared state."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    let imports = file.imports().filter(|(_, from)| *from == "solid-js");
    for specifier in imports.flat_map(|(import, _)| import.specifiers.iter().flatten()) {
        let ImportDeclarationSpecifier::ImportSpecifier(name) = specifier else { continue };
        let imported = name.imported.name();
        let (line, column) = file.position(name.span.start);
        if imported == "createContext" {
            let problem = "The file imports `createContext`.";
            let fix = "Use a prop, or `PageContext` in a page.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
        if imported == "createStore" {
            let problem = "The file imports `createStore`.";
            let fix = "Use `createSignal`, or `PageContext` in a page, or `Module` in a module.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    }
    diagnostics
}
