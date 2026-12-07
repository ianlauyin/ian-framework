// A top-level declaration is an arrow function.
// Write a `function` declaration.
// Why a lint rule: A `function` declaration is hoisted, so the private functions can be below the exported items.

use oxc_ast::ast::{
    Declaration, ExportDefaultDeclarationKind, Expression, Statement, VariableDeclaration,
};

use crate::file::ts::source::TsFile;
use crate::rule::diagnostic::Diagnostic;
use crate::rule::report::RuleReport;
use crate::rule::ts::TsRule;

const RULE: &str = "no-top-level-arrow";

const FIX: &str = "Write a `function` declaration.";

const ALLOWED: [&str; 2] = ["initialState", "initialStore"];

pub(crate) const TS_RULE: TsRule = TsRule::file(check);

pub fn check(file: &TsFile) -> Vec<Diagnostic> {
    let Some(program) = file.program else {
        return Vec::new();
    };
    let mut report = RuleReport::new(file.path, file.source, RULE);
    for statement in &program.body {
        match statement {
            Statement::VariableDeclaration(variable) => variables(&mut report, variable),
            Statement::ExportDeclaration(export) => {
                if let Declaration::VariableDeclaration(variable) = &export.declaration {
                    variables(&mut report, variable);
                }
            }
            Statement::ExportDefaultDeclaration(export) => {
                if let ExportDefaultDeclarationKind::ArrowFunctionExpression(_) = export.declaration
                {
                    report.at_offset(
                        export.span.start,
                        "The default export is an arrow function.",
                        FIX,
                    );
                }
            }
            _ => {}
        }
    }
    report.finish()
}

fn variables(report: &mut RuleReport<'_>, variable: &VariableDeclaration<'_>) {
    for declarator in &variable.declarations {
        let Some(init) = &declarator.init else {
            continue;
        };
        if !matches!(
            init.without_parentheses(),
            Expression::ArrowFunctionExpression(_)
        ) {
            continue;
        }
        let name = declarator.id.get_identifier_name();
        if name.is_some_and(|name| ALLOWED.contains(&name.as_str())) {
            continue;
        }
        let name = name.map_or_else(
            || "A top-level declaration".to_owned(),
            |name| format!("`{name}`"),
        );
        report.at_offset(
            declarator.span.start,
            format!("{name} is an arrow function."),
            FIX,
        );
    }
}
