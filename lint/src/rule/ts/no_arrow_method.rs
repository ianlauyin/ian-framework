// A method of a class that extends `PageContext` or `Module` is an arrow function.
// Write the method as a class method.
// Why a lint rule: An arrow function property is an instance field. It is not on the prototype, so a subclass cannot override it and call `super`.

use crate::diagnostic::Diagnostic;
use crate::file::ts::kind::Kind;
use crate::file::ts::source::TsFile;
use crate::rule::Rule;
use crate::rule::report::RuleReport;
use crate::rule::ts::TsRule;

pub const RULE: Rule = Rule {
    id: "no-arrow-method",
    reason: "An arrow function property is an instance field. It is not on the prototype, so a subclass cannot override it and call `super`.",
};

const BASES: [&str; 2] = ["PageContext", "Module"];

pub(crate) const TS_RULE: TsRule = TsRule::source(check);

pub fn check(file: &TsFile) -> Vec<Diagnostic> {
    let mut report = RuleReport::new(file.path, file.source, RULE);
    for (class, node) in file.nodes.iter().enumerate() {
        if !matches!(node.kind, Kind::Class { extends: Some(base), .. } if BASES.contains(&base)) {
            continue;
        }
        for member in file.members(class) {
            let Kind::ClassProperty {
                name,
                value: Some(value),
                ..
            } = &member.kind
            else {
                continue;
            };
            if !file
                .function(*value)
                .is_some_and(|function| function.is_arrow)
            {
                continue;
            }
            let name = if name.is_empty() {
                "A method".to_owned()
            } else {
                format!("`{name}`")
            };
            report.at_offset(
                member.span.start,
                format!("{name} is an arrow function."),
                "Write the method as a class method.",
            );
        }
    }
    report.finish()
}
