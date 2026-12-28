use std::path::Path;

use oxc_ast::AstKind;
use oxc_ast::ast::Expression;
use oxc_span::GetSpan as _;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

use crate::file::ts::TsFileExt as _;

pub const RULE: Rule = Rule {
    id: "no-direct-browser-io",
    reason: Some("`ian-framework-fe` gives each request the same credentials and the same errors, and gives each storage key a type. A direct call to the browser has none of these."),
};

const REQUEST_APIS: [&str; 2] = ["fetch", "XMLHttpRequest"];
const STORAGE_APIS: [&str; 2] = ["localStorage", "sessionStorage"];

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    let nodes = file.semantic.nodes();
    for node in nodes.iter() {
        let name = if let AstKind::IdentifierReference(reference) = node.kind() {
            // The name of a type is also a reference.
            let is_type = matches!(nodes.parent_kind(node.id()), AstKind::TSTypeReference(_));
            if is_type || file.symbol(reference).is_some() {
                continue;
            }
            reference.name.as_str()
        } else if let AstKind::StaticMemberExpression(member) = node.kind() {
            let Expression::Identifier(object) = &member.object else { continue };
            let is_global = matches!(object.name.as_str(), "window" | "globalThis" | "self") && file.symbol(object).is_none();
            if !is_global {
                continue;
            }
            member.property.name.as_str()
        } else {
            continue;
        };
        if REQUEST_APIS.contains(&name) {
            let (line, column) = file.position(node.kind().span().start);
            let problem = format!("The file uses `{name}` of the browser directly.");
            let fix = "Send a request to the API with `ajax` or `upload` in a function in `util/ajax/api`. Download a file with `downloadFile` of `ian-framework-fe`.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
        if STORAGE_APIS.contains(&name) {
            let (line, column) = file.position(node.kind().span().start);
            let problem = format!("The file uses `{name}` of the browser directly.");
            let fix = "Use `createStorage` of `ian-framework-fe`.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    }
    diagnostics
}
