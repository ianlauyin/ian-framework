// `{page}.action` is not a constant at the top of a component.
// Declare `const pageAction = {page}.action;` as a statement of the component body, and use the constant.
// Why a lint rule: `action` reads the page from the context. An event handler runs with no owner, so the read throws there.

use oxc_ast::ast::{
    Declaration, ExportDefaultDeclarationKind, Expression, Function, Statement,
    StaticMemberExpression, VariableDeclarationKind,
};
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk::walk_static_member_expression;

use crate::file::ts::source::TsFile;
use crate::rule::diagnostic::Diagnostic;
use crate::rule::report::RuleReport;
use crate::rule::ts::TsRule;

const RULE: &str = "page-action-first";

const PROPERTY: &str = "action";
const SUFFIX: &str = "Page";

pub(crate) const TS_RULE: TsRule = TsRule::source(check);

pub fn check(file: &TsFile) -> Vec<Diagnostic> {
    let Some(program) = file.program else {
        return Vec::new();
    };
    let mut report = RuleReport::new(file.path, file.source, RULE);
    let mut allowed = Vec::new();
    for statement in &program.body {
        match statement {
            Statement::FunctionDeclaration(function) => constants(&mut allowed, function),
            Statement::ExportDeclaration(export) => {
                if let Declaration::FunctionDeclaration(function) = &export.declaration {
                    constants(&mut allowed, function);
                }
            }
            Statement::ExportDefaultDeclaration(export) => {
                if let ExportDefaultDeclarationKind::FunctionDeclaration(function) =
                    &export.declaration
                {
                    constants(&mut allowed, function);
                }
            }
            _ => {}
        }
    }
    let mut reads = Reads {
        report: &mut report,
        allowed,
    };
    reads.visit_program(program);
    report.finish()
}

struct Reads<'a, 'b> {
    report: &'b mut RuleReport<'a>,
    allowed: Vec<u32>,
}

impl<'ast> Visit<'ast> for Reads<'_, '_> {
    fn visit_static_member_expression(&mut self, it: &StaticMemberExpression<'ast>) {
        if let Some(page) = page(it)
            && !self.allowed.contains(&it.span.start)
        {
            self.report.at_offset(
                it.span.start,
                format!("`{page}.{PROPERTY}` is not a constant at the top of a component."),
                format!(
                    "Declare `const pageAction = {page}.{PROPERTY};` as a statement of the component body, and use the constant."
                ),
            );
        }
        walk_static_member_expression(self, it);
    }
}

fn constants(allowed: &mut Vec<u32>, function: &Function<'_>) {
    let Some(body) = &function.body else {
        return;
    };
    for statement in &body.statements {
        let Statement::VariableDeclaration(variable) = statement else {
            continue;
        };
        if variable.kind != VariableDeclarationKind::Const {
            continue;
        }
        for declarator in &variable.declarations {
            if let Some(Expression::StaticMemberExpression(member)) = &declarator.init
                && page(member).is_some()
            {
                allowed.push(member.span.start);
            }
        }
    }
}

fn page<'a>(member: &'a StaticMemberExpression<'_>) -> Option<&'a str> {
    if member.property.name.as_str() != PROPERTY {
        return None;
    }
    let Expression::Identifier(object) = &member.object else {
        return None;
    };
    let name = object.name.as_str();
    name.ends_with(SUFFIX).then_some(name)
}
