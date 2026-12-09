// The private method `{name}` is before a method that is not private.
// Move the private methods below all the other methods of the class.
// Why a lint rule: That order keeps the public methods of a class in one place.

use crate::diagnostic::Diagnostic;
use crate::file::ts::kind::Kind;
use crate::file::ts::source::TsFile;
use crate::rule::Rule;
use crate::rule::report::RuleReport;
use crate::rule::ts::TsRule;

pub const RULE: Rule = Rule {
    id: "private-method-order",
    reason: "That order keeps the public methods of a class in one place.",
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
        let is_private = |index: usize| {
            matches!(
                methods[index].kind,
                Kind::ClassMethod {
                    is_private: true,
                    ..
                }
            )
        };
        let Some(last) = (0..methods.len()).rposition(|index| !is_private(index)) else {
            continue;
        };
        for method in &methods[..last] {
            let Kind::ClassMethod {
                name,
                hash_name,
                is_private: true,
                ..
            } = method.kind
            else {
                continue;
            };
            report.at_offset(
                method.span.start,
                format!(
                    "The private method {} is before a method that is not private.",
                    method_name(hash_name, name)
                ),
                "Move the private methods below all the other methods of the class.",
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
