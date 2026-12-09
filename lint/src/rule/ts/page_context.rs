// The page context does not import `PageContext` from `ian-framework-fe`.
// Import `PageContext` from `ian-framework-fe`.
// The page context has no exported class that extends `PageContext`.
// Write the page context as an exported class that extends `PageContext`.
// The page context has no constant `initialState`.
// Declare `const initialState` with the store type from `./type`.
// The type of `initialState` does not come from `./type`.
// Give `initialState` the store type from `./type`.
// Why a lint rule: Each page context has the same shape, and the store type of a page is in one file.

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::ts::declaration::{Constant, constant, declaration, imports};
use crate::file::ts::kind::Kind;
use crate::file::ts::source::TsFile;
use crate::rule::Rule;
use crate::rule::report::RuleReport;
use crate::rule::ts::TsRule;

pub const RULE: Rule = Rule {
    id: "page-context",
    reason: "Each page context has the same shape, and the store type of a page is in one file.",
};

const BASE: &str = "PageContext";
const PACKAGE: &str = "ian-framework-fe";
const INITIAL: &str = "initialState";
const TYPES: &str = "./type";

pub(crate) const TS_RULE: TsRule = TsRule::source(check);

pub fn check(file: &TsFile) -> Vec<Diagnostic> {
    let place = Place::new(file.path, file.srcs);
    let ["page", _, "context.ts"] = place.parts()[..] else {
        return Vec::new();
    };
    let mut report = RuleReport::new(file.path, file.source, RULE);
    if !imports(file, PACKAGE)
        .iter()
        .any(|(imported, local)| *imported == BASE && *local == BASE)
    {
        report.at_offset(
            0,
            format!("The page context does not import `{BASE}` from `{PACKAGE}`."),
            format!("Import `{BASE}` from `{PACKAGE}`."),
        );
    }
    // The types in `extends PageContext<...>` of the exported class.
    let class = file.children(0).find_map(|(statement, _)| {
        let (class, true) = declaration(file, statement) else {
            return None;
        };
        let Kind::Class {
            extends: Some(BASE),
            extends_types,
            ..
        } = file.kind(class)
        else {
            return None;
        };
        Some(extends_types)
    });
    if class.is_none() {
        report.at_offset(
            0,
            format!("The page context has no exported class that extends `{BASE}`."),
            format!("Write the page context as an exported class that extends `{BASE}`."),
        );
    }
    let has_no_store = class.is_some_and(
        |types| matches!(types[..], [only] if matches!(file.kind(only), Kind::ObjectKeyword)),
    );
    match constant(file, INITIAL) {
        Constant::Absent if has_no_store => {}
        Constant::Absent => report.at_offset(
            0,
            format!("The page context has no constant `{INITIAL}`."),
            format!("Declare `const {INITIAL}` with the store type from `{TYPES}`."),
        ),
        Constant::Untyped(offset) => report_type(&mut report, offset),
        Constant::Typed(offset, name) => {
            if !imports(file, TYPES).iter().any(|(_, local)| *local == name) {
                report_type(&mut report, offset);
            }
        }
    }
    report.finish()
}

fn report_type(report: &mut RuleReport<'_>, offset: u32) {
    report.at_offset(
        offset,
        format!("The type of `{INITIAL}` does not come from `{TYPES}`."),
        format!("Give `{INITIAL}` the store type from `{TYPES}`."),
    );
}
