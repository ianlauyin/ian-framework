// This item is out of declaration order.
// Put imports first, then private types and constants, then exported items, then private interfaces, then private functions.
// Why a lint rule: That order keeps the exported items in one place.

use crate::diagnostic::Diagnostic;
use crate::file::ts::kind::Kind;
use crate::file::ts::source::TsFile;
use crate::rule::Rule;
use crate::rule::report::RuleReport;
use crate::rule::ts::TsRule;

pub const RULE: Rule = Rule {
    id: "declaration-order",
    reason: "That order keeps the exported items in one place.",
};

pub(crate) const TS_RULE: TsRule = TsRule::source(check);

const IMPORT: u8 = 0;
const PRIVATE_TYPE_OR_CONSTANT: u8 = 1;
const EXPORT: u8 = 2;
const PRIVATE_INTERFACE: u8 = 3;
const PRIVATE_FUNCTION: u8 = 4;

pub fn check(file: &TsFile) -> Vec<Diagnostic> {
    let mut report = RuleReport::new(file.path, file.source, RULE);
    let mut last: Option<u8> = None;
    for (_, statement) in file.children(0) {
        let Some(group) = group(&statement.kind) else {
            continue;
        };
        if last.is_some_and(|previous| group < previous) {
            report.at_offset(
                statement.span.start,
                "This item is out of declaration order.",
                "Put imports first, then private types and constants, then exported items, then private interfaces, then private functions.",
            );
        }
        last = Some(last.map_or(group, |previous| previous.max(group)));
    }
    report.finish()
}

const fn group(statement: &Kind) -> Option<u8> {
    match statement {
        Kind::Import { .. } | Kind::ImportEquals => Some(IMPORT),
        Kind::Variables { .. }
        | Kind::TypeDeclaration {
            is_interface: false,
            ..
        } => Some(PRIVATE_TYPE_OR_CONSTANT),
        Kind::Export
        | Kind::ExportDefault
        | Kind::ExportNames { .. }
        | Kind::ExportAll { .. }
        | Kind::ExportAssignment => Some(EXPORT),
        Kind::TypeDeclaration {
            is_interface: true, ..
        } => Some(PRIVATE_INTERFACE),
        Kind::Function(function) if !function.is_arrow => Some(PRIVATE_FUNCTION),
        _ => None,
    }
}
