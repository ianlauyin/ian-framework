// A top-level declaration is an arrow function.
// Write a `function` declaration.
// Why a lint rule: A `function` declaration is hoisted, so the private functions can be below the exported items.

use crate::diagnostic::Diagnostic;
use crate::file::ts::declaration::declaration;
use crate::file::ts::declared::Declared;
use crate::file::ts::kind::Kind;
use crate::file::ts::source::TsFile;
use crate::rule::Rule;
use crate::rule::report::RuleReport;
use crate::rule::ts::TsRule;

pub const RULE: Rule = Rule {
    id: "no-top-level-arrow",
    reason: "A `function` declaration is hoisted, so the private functions can be below the exported items.",
};

const FIX: &str = "Write a `function` declaration.";

const ALLOWED: [&str; 2] = ["initialState", "initialStore"];

pub(crate) const TS_RULE: TsRule = TsRule::file(check);

pub fn check(file: &TsFile) -> Vec<Diagnostic> {
    let mut report = RuleReport::new(file.path, file.source, RULE);
    for (statement, node) in file.children(0) {
        if matches!(node.kind, Kind::ExportDefault) {
            let is_arrow = file.children(statement).next().is_some_and(
                |(_, value)| matches!(&value.kind, Kind::Function(function) if function.is_arrow),
            );
            if is_arrow {
                report.at_offset(
                    node.span.start,
                    "The default export is an arrow function.",
                    FIX,
                );
            }
            continue;
        }
        let (variables, _) = declaration(file, statement);
        if !matches!(file.kind(variables), Kind::Variables { .. }) {
            continue;
        }
        for (_, declarator) in file.children(variables) {
            let Kind::Declarator {
                declared,
                init: Some(init),
                ..
            } = &declarator.kind
            else {
                continue;
            };
            if !file
                .function(*init)
                .is_some_and(|function| function.is_arrow)
            {
                continue;
            }
            let name = if let Declared::Name(name) = declared {
                Some(name.text)
            } else {
                None
            };
            if name.is_some_and(|name| ALLOWED.contains(&name)) {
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
    report.finish()
}
