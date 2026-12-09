// The type `{name}` is in the `index.ts` of a module.
// Move the type to `type.ts`.
// The module has no exported class `{Module}Module` that extends `Module`.
// Write the module as `export class {Module}Module extends Module<{Module}Store>`.
// The module does not import `Module` from `ian-framework-fe`.
// Import `Module` from `ian-framework-fe`.
// The module has no constant `initialStore`.
// Declare `const initialStore` with the store type from `./type`.
// The type of `initialStore` does not come from `./type`.
// Give `initialStore` the store type from `./type`.
// The `index.ts` of a module has code that is not `initialStore` or the module class.
// Keep only `initialStore` and the module class in the file.
// Why a lint rule: Each module has the same shape, and only a page or a module gets the module, through `this.modules`.

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::ts::declaration::{Constant, constant, declaration, imports};
use crate::file::ts::declared::Declared;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::NodeIndex;
use crate::file::ts::source::TsFile;
use crate::rule::Rule;
use crate::rule::report::RuleReport;
use crate::rule::ts::TsRule;

pub const RULE: Rule = Rule {
    id: "module-shape",
    reason: "Each module has the same shape, and only a page or a module gets the module, through `this.modules`.",
};

const BASE: &str = "Module";
const PACKAGE: &str = "ian-framework-fe";
const INITIAL: &str = "initialStore";
const TYPES: &str = "./type";

pub(crate) const TS_RULE: TsRule = TsRule::source(check);

pub fn check(file: &TsFile) -> Vec<Diagnostic> {
    let place = Place::new(file.path, file.srcs);
    let ["module", folder, "index.ts"] = place.parts()[..] else {
        return Vec::new();
    };
    let class = format!("{}{BASE}", pascal_case(folder));
    let mut report = RuleReport::new(file.path, file.source, RULE);
    if !imports(file, PACKAGE)
        .iter()
        .any(|(imported, local)| *imported == BASE && *local == BASE)
    {
        report.at_offset(
            0,
            format!("The module does not import `{BASE}` from `{PACKAGE}`."),
            format!("Import `{BASE}` from `{PACKAGE}`."),
        );
    }
    match constant(file, INITIAL) {
        Constant::Absent => report.at_offset(
            0,
            format!("The module has no constant `{INITIAL}`."),
            format!("Declare `const {INITIAL}` with the store type from `{TYPES}`."),
        ),
        Constant::Untyped(offset) => report_type(&mut report, offset),
        Constant::Typed(offset, name) => {
            if !imports(file, TYPES).iter().any(|(_, local)| *local == name) {
                report_type(&mut report, offset);
            }
        }
    }
    let has_class = file
        .children(0)
        .any(|(statement, _)| is_module_class(file, statement, &class));
    for (statement, node) in file.children(0) {
        if matches!(node.kind, Kind::Import { .. }) {
            continue;
        }
        let (declared, _) = declaration(file, statement);
        if let Kind::TypeDeclaration { name, .. } = file.kind(declared) {
            report.at_offset(
                node.span.start,
                format!("The type `{name}` is in the `index.ts` of a module."),
                "Move the type to `type.ts`.",
            );
            continue;
        }
        if is_module_class(file, statement, &class) || is_initial_store(file, declared) {
            continue;
        }
        if !has_class && matches!(file.kind(declared), Kind::Class { .. }) {
            continue;
        }
        report.at_offset(
            node.span.start,
            format!(
                "The `index.ts` of a module has code that is not `{INITIAL}` or the module class."
            ),
            format!("Keep only `{INITIAL}` and the module class in the file."),
        );
    }
    if !has_class {
        report.at_offset(
            0,
            format!("The module has no exported class `{class}` that extends `{BASE}`."),
            format!(
                "Write the module as `export class {class} extends {BASE}<{}Store>`.",
                pascal_case(folder)
            ),
        );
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

fn is_module_class(file: &TsFile, statement: NodeIndex, name: &str) -> bool {
    let (class, exported) = declaration(file, statement);
    exported
        && matches!(file.kind(class), Kind::Class { name: Some(found), extends: Some(BASE), .. } if *found == name)
}

fn is_initial_store(file: &TsFile, variables: NodeIndex) -> bool {
    if !matches!(file.kind(variables), Kind::Variables { is_const: true, .. }) {
        return false;
    }
    let mut declarators = file
        .children(variables)
        .filter(|(_, child)| matches!(child.kind, Kind::Declarator { .. }));
    matches!(
        (declarators.next(), declarators.next()),
        (Some((_, declarator)), None) if matches!(&declarator.kind, Kind::Declarator { declared: Declared::Name(name), .. } if name.text == INITIAL)
    )
}

fn pascal_case(name: &str) -> String {
    let mut out = String::new();
    for word in name.split(['-', '_']) {
        let mut chars = word.chars();
        let Some(first) = chars.next() else {
            continue;
        };
        out.extend(first.to_uppercase());
        out.push_str(chars.as_str());
    }
    out
}
