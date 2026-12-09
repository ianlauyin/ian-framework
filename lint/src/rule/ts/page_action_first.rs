// `{page}.action` is not a constant at the top of a component.
// Declare `const pageAction = {page}.action;` as a statement of the component body, and use the constant.
// Why a lint rule: `action` reads the page from the context. An event handler runs with no owner, so the read throws there.

use crate::diagnostic::Diagnostic;
use crate::file::ts::kind::Kind;
use crate::file::ts::source::TsFile;
use crate::rule::Rule;
use crate::rule::report::RuleReport;
use crate::rule::ts::TsRule;

pub const RULE: Rule = Rule {
    id: "page-action-first",
    reason: "`action` reads the page from the context. An event handler runs with no owner, so the read throws there.",
};

const PROPERTY: &str = "action";
const SUFFIX: &str = "Page";

pub(crate) const TS_RULE: TsRule = TsRule::source(check);

pub fn check(file: &TsFile) -> Vec<Diagnostic> {
    let mut report = RuleReport::new(file.path, file.source, RULE);
    for (member, node) in file.nodes.iter().enumerate() {
        let Kind::Member {
            object,
            property: PROPERTY,
        } = node.kind
        else {
            continue;
        };
        let Some(page) = file
            .identifier_name(object)
            .filter(|name| name.ends_with(SUFFIX))
        else {
            continue;
        };
        if is_component_constant(file, member) {
            continue;
        }
        report.at_offset(
            node.span.start,
            format!("`{page}.{PROPERTY}` is not a constant at the top of a component."),
            format!("Declare `const pageAction = {page}.{PROPERTY};` as a statement of the component body, and use the constant."),
        );
    }
    report.finish()
}

/// The node at `member` is the full value of a `const` that is a direct statement of the body of a top-level function declaration.
fn is_component_constant(file: &TsFile, member: usize) -> bool {
    let mut ancestors = file.ancestors(member);
    let mut next = || {
        ancestors
            .next()
            .map(|ancestor| (ancestor, file.kind(ancestor)))
    };
    if !matches!(next(), Some((_, Kind::Declarator { init: Some(init), .. })) if *init == member) {
        return false;
    }
    if !matches!(next(), Some((_, Kind::Variables { is_const: true, .. }))) {
        return false;
    }
    if !matches!(next(), Some((_, Kind::FunctionBody))) {
        return false;
    }
    if !matches!(next(), Some((_, Kind::Function(function))) if !function.is_arrow) {
        return false;
    }
    match next() {
        Some((0, _)) => true,
        Some((_, Kind::Export | Kind::ExportDefault)) => matches!(next(), Some((0, _))),
        _ => false,
    }
}
