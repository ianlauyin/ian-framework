// A class or an interface in an ajax file uses `extends`.
// Write the members out in full.
// Why a lint rule: An ajax file shows the whole request and response in one place, and `extends` hides part of it.

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::ts::kind::Kind;
use crate::file::ts::source::TsFile;
use crate::rule::Rule;
use crate::rule::report::RuleReport;
use crate::rule::ts::TsRule;

pub const RULE: Rule = Rule {
    id: "ajax-no-extends",
    reason: "An ajax file shows the whole request and response in one place, and `extends` hides part of it.",
};

const FIX: &str = "Write the members out in full.";

pub(crate) const TS_RULE: TsRule = TsRule::source(check);

pub fn check(file: &TsFile) -> Vec<Diagnostic> {
    let place = Place::new(file.path, file.srcs);
    if !matches!(&*place.parts(), ["util", "ajax", _, ..]) {
        return Vec::new();
    }
    let mut report = RuleReport::new(file.path, file.source, RULE);
    for node in &file.nodes {
        match node.kind {
            Kind::Class {
                has_extends: true, ..
            } => report.at_offset(node.span.start, "A class uses `extends`.", FIX),
            Kind::TypeDeclaration {
                name,
                extends: Some(extends),
                ..
            } => {
                report.at_offset(
                    extends.start,
                    format!("The interface `{name}` uses `extends`."),
                    FIX,
                );
            }
            _ => {}
        }
    }
    report.finish()
}
