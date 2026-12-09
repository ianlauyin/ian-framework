// The file has no named export `{name}`.
// Export the component with the name of its folder.
// The props type `{name}` does not have the name `Props`.
// Name the props type `Props`.
// The props type does not have the name `Props`.
// Name the props type `Props`, and declare it as an interface.
// The props type `Props` is not an interface.
// Declare the props type as an interface.
// The props type `Props` is not exported.
// Export the props type.
// The props type `Props` is after the component.
// Declare the props type before the component.
// Why a lint rule: The folder name gives the component name, and each component has the same name for its props type. An exported props type before the component lets a caller read the props first and import them.

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::ts::declaration::declaration;
use crate::file::ts::declared::Declared;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::NodeIndex;
use crate::file::ts::source::TsFile;
use crate::rule::Rule;
use crate::rule::report::RuleReport;
use crate::rule::ts::TsRule;

pub const RULE: Rule = Rule {
    id: "component-folder",
    reason: "The folder name gives the component name, and each component has the same name for its props type. An exported props type before the component lets a caller read the props first and import them.",
};

const PROPS: &str = "Props";

pub(crate) const TS_RULE: TsRule = TsRule::source(check);

pub fn check(file: &TsFile) -> Vec<Diagnostic> {
    let place = Place::new(file.path, file.srcs);
    let ["component", .., folder, "index.tsx"] = place.parts()[..] else {
        return Vec::new();
    };
    let mut report = RuleReport::new(file.path, file.source, RULE);
    let Some((start, component)) = file.children(0).find_map(|(statement, node)| {
        component(file, statement, folder).map(|component| (node.span.start, component))
    }) else {
        report.at_offset(
            0,
            format!("The file has no named export `{folder}`."),
            "Export the component with the name of its folder.",
        );
        return report.finish();
    };
    let Some(props_type) = first_param_type(file, component) else {
        return report.finish();
    };
    let offset = file.span(props_type).start;
    match file.kind(props_type) {
        Kind::TypeReference { name: PROPS } => check_props(&mut report, file, start),
        Kind::TypeReference { name } if !name.contains('.') => report.at_offset(
            offset,
            format!("The props type `{name}` does not have the name `{PROPS}`."),
            format!("Name the props type `{PROPS}`."),
        ),
        _ => report.at_offset(
            offset,
            format!("The props type does not have the name `{PROPS}`."),
            format!("Name the props type `{PROPS}`, and declare it as an interface."),
        ),
    }
    report.finish()
}

fn check_props(report: &mut RuleReport<'_>, file: &TsFile, component_start: u32) {
    let props = file.children(0).find_map(|(statement, node)| {
        let (declared, exported) = declaration(file, statement);
        let Kind::TypeDeclaration {
            name: PROPS,
            is_interface,
            ..
        } = *file.kind(declared)
        else {
            return None;
        };
        Some((node.span.start, exported, is_interface))
    });
    let Some((offset, exported, is_interface)) = props else {
        return;
    };
    if !is_interface {
        report.at_offset(
            offset,
            format!("The props type `{PROPS}` is not an interface."),
            "Declare the props type as an interface.",
        );
    }
    if !exported {
        report.at_offset(
            offset,
            format!("The props type `{PROPS}` is not exported."),
            "Export the props type.",
        );
    }
    if offset > component_start {
        report.at_offset(
            offset,
            format!("The props type `{PROPS}` is after the component."),
            "Declare the props type before the component.",
        );
    }
}

/// The function or the declarator of the component `name`, when the statement exports it.
fn component(file: &TsFile, statement: NodeIndex, name: &str) -> Option<NodeIndex> {
    let (declared, true) = declaration(file, statement) else {
        return None;
    };
    match file.kind(declared) {
        Kind::Function(function) => function.name.is_some_and(|found| found.text == name).then_some(declared),
        Kind::Variables { .. } => file
            .children(declared)
            .find(|(_, declarator)| matches!(&declarator.kind, Kind::Declarator { declared: Declared::Name(found), .. } if found.text == name))
            .map(|(declarator, _)| declarator),
        _ => None,
    }
}

fn first_param_type(file: &TsFile, component: NodeIndex) -> Option<NodeIndex> {
    let function = if let Kind::Declarator { init, .. } = file.kind(component) {
        (*init)?
    } else {
        component
    };
    if !matches!(file.kind(function), Kind::Function(_)) {
        return None;
    }
    let (params, _) = file
        .children(function)
        .find(|(_, child)| matches!(child.kind, Kind::Params))?;
    let (_, first) = file.children(params).next()?;
    let Kind::Param {
        type_annotation, ..
    } = first.kind
    else {
        return None;
    };
    type_annotation
}
