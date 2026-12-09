// The override method `{name}` is before the constructor, or after a method that is not an override.
// Move the override methods below the constructor and above the other methods of the class.
// Why a lint rule: That order keeps the constructor at the top of a class, and the methods that change the base class directly below it.

use crate::diagnostic::Diagnostic;
use crate::file::ts::kind::Kind;
use crate::file::ts::source::TsFile;
use crate::rule::Rule;
use crate::rule::report::RuleReport;
use crate::rule::ts::TsRule;

pub const RULE: Rule = Rule {
    id: "override-method-order",
    reason: "That order keeps the constructor at the top of a class, and the methods that change the base class directly below it.",
};

pub(crate) const TS_RULE: TsRule = TsRule::source(check);

pub fn check(file: &TsFile) -> Vec<Diagnostic> {
    let mut report = RuleReport::new(file.path, file.source, RULE);
    for (class, node) in file.nodes.iter().enumerate() {
        if !matches!(node.kind, Kind::Class { .. }) {
            continue;
        }
        let methods: Vec<_> = file
            .members(class)
            .filter(|member| matches!(member.kind, Kind::ClassMethod { .. }))
            .collect();
        let constructor = methods.iter().position(|method| {
            matches!(
                method.kind,
                Kind::ClassMethod {
                    is_constructor: true,
                    ..
                }
            )
        });
        let mut other = false;
        for (index, method) in methods.iter().enumerate() {
            let Kind::ClassMethod {
                name,
                hash_name,
                is_constructor: false,
                is_override,
                ..
            } = method.kind
            else {
                continue;
            };
            if !is_override {
                other = true;
                continue;
            }
            let place = if constructor.is_some_and(|constructor| index < constructor) {
                "before the constructor"
            } else if other {
                "after a method that is not an override"
            } else {
                continue;
            };
            report.at_offset(
                method.span.start,
                format!("The override method {} is {place}.", method_name(hash_name, name)),
                "Move the override methods below the constructor and above the other methods of the class.",
            );
        }
    }
    report.finish()
}

fn method_name(hash_name: Option<&str>, name: &str) -> String {
    match hash_name {
        Some(name) => format!("`#{name}`"),
        None if name.is_empty() => "a method".to_owned(),
        None => format!("`{name}`"),
    }
}
