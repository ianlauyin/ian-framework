use std::path::Path;

use oxc_ast::AstKind;
use oxc_ast::ast::Expression;

use crate::diagnostic::Diagnostic;
use crate::file::ts::TsFile;
use crate::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-import-meta-glob",
    reason: Some("`import.meta.glob` does not show which files it imports, and a missing file does not fail the build."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    if !path.starts_with("src") {
        return diagnostics;
    }
    for node in file.semantic.nodes().iter() {
        let AstKind::StaticMemberExpression(member) = node.kind() else { continue };
        if member.property.name != "glob" || !matches!(member.object, Expression::ImportMeta(_)) {
            continue;
        }
        let (line, column) = file.position(member.span.start);
        let problem = "`import.meta.glob` loads files by a pattern.";
        let fix = "Import each file, and put the imports in a `Record`.";
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}
