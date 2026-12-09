// The action name of `Logger.capture` is not `{name}`.
// Write the action name as the page name, `/`, and the name of the method.
// Why a lint rule: The action name in a log event gives the page and the method that made the event.

use crate::diagnostic::Diagnostic;
use crate::file::ts::kind::Kind;
use crate::file::ts::source::TsFile;
use crate::rule::Rule;
use crate::rule::report::RuleReport;
use crate::rule::ts::TsRule;

pub const RULE: Rule = Rule {
    id: "capture-action-name",
    reason: "The action name in a log event gives the page and the method that made the event.",
};

const BASE: &str = "PageContext";
const SUFFIX: &str = "Page";

pub(crate) const TS_RULE: TsRule = TsRule::source(check);

pub fn check(file: &TsFile) -> Vec<Diagnostic> {
    let mut report = RuleReport::new(file.path, file.source, RULE);
    for (call, node) in file.nodes.iter().enumerate() {
        let Kind::Call { callee, arguments } = &node.kind else {
            continue;
        };
        if !is_capture(file, *callee) {
            continue;
        }
        let Some(expected) = action_name(file, call) else {
            continue;
        };
        let first = arguments.first();
        let found = first.and_then(|first| {
            if let Kind::String { value } = file.kind(*first) {
                Some(*value)
            } else {
                None
            }
        });
        if found != Some(expected.as_str()) {
            report.at_offset(
                first.map_or(node.span.start, |first| file.span(*first).start),
                format!("The action name of `Logger.capture` is not `{expected}`."),
                "Write the action name as the page name, `/`, and the name of the method.",
            );
        }
    }
    report.finish()
}

/// The page name, `/`, and the name of the method that contains the call. The class of the method extends `PageContext`.
fn action_name(file: &TsFile, call: usize) -> Option<String> {
    let mut method = None;
    for ancestor in file.ancestors(call) {
        match file.kind(ancestor) {
            Kind::ClassMethod { name, .. } if method.is_none() => method = Some(*name),
            Kind::Class {
                name,
                extends: Some(BASE),
                ..
            } => {
                let method = method.filter(|method| !method.is_empty())?;
                let name = (*name)?;
                let name = name.strip_suffix(SUFFIX).unwrap_or(name);
                let mut chars = name.chars();
                let first = chars.next()?;
                let page: String = first.to_lowercase().chain(chars).collect();
                return Some(format!("{page}/{method}"));
            }
            Kind::Class { .. } => return None,
            _ => {}
        }
    }
    None
}

fn is_capture(file: &TsFile, callee: usize) -> bool {
    let Kind::Member {
        object,
        property: "capture",
    } = file.kind(file.without_parentheses(callee))
    else {
        return false;
    };
    file.identifier_name(*object) == Some("Logger")
}
