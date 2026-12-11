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

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::ts::TsFile;
use crate::file::ts::declared::Declared;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::Node;
use crate::file::ts::node::NodeIndex;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "component-folder",
    reason: Some(
        "The folder name gives the component name, and each component has the same name for its props type. An exported props type before the component lets a caller read the props first and import them.",
    ),
};

const PROPS: &str = "Props";

pub fn diagnose(path: &Path, file: &TsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = Place::new(path, srcs);
    let ["component", .., folder, "index.tsx"] = place.parts()[..] else {
        return Vec::new();
    };
    let mut diagnostics = Vec::new();
    let Some((start, component)) = children(file, 0).find_map(|(statement, node)| component(file, statement, folder).map(|component| (node.span.start, component))) else {
        diagnostics.push(Diagnostic::ian_lint(
            path,
            1,
            1,
            RULE,
            format!("The file has no named export `{folder}`."),
            "Export the component with the name of its folder.",
        ));
        return diagnostics;
    };
    let Some(props_type) = first_param_type(file, component) else {
        return diagnostics;
    };
    let Some(props) = file.nodes.get(props_type) else {
        return diagnostics;
    };
    let type_name = if let Kind::TypeReference { name } = &props.kind { Some(name) } else { None };
    if type_name.is_some_and(|name| name == PROPS) {
        check_props(&mut diagnostics, path, file, start);
    } else if let Some(name) = type_name.filter(|name| !name.contains('.')) {
        diagnostics.push(Diagnostic::ian_lint(
            path,
            props.line,
            props.column,
            RULE,
            format!("The props type `{name}` does not have the name `{PROPS}`."),
            format!("Name the props type `{PROPS}`."),
        ));
    } else {
        diagnostics.push(Diagnostic::ian_lint(
            path,
            props.line,
            props.column,
            RULE,
            format!("The props type does not have the name `{PROPS}`."),
            format!("Name the props type `{PROPS}`, and declare it as an interface."),
        ));
    }
    diagnostics
}

fn check_props(diagnostics: &mut Vec<Diagnostic>, path: &Path, file: &TsFile, component_start: u32) {
    let props = children(file, 0).find_map(|(statement, node)| {
        let (declared, exported) = declaration(file, statement);
        let Kind::TypeDeclaration { name, is_interface, .. } = file.kind(declared) else {
            return None;
        };
        (name == PROPS).then_some((node, exported, *is_interface))
    });
    let Some((props, exported, is_interface)) = props else {
        return;
    };
    if !is_interface {
        diagnostics.push(Diagnostic::ian_lint(
            path,
            props.line,
            props.column,
            RULE,
            format!("The props type `{PROPS}` is not an interface."),
            "Declare the props type as an interface.",
        ));
    }
    if !exported {
        diagnostics.push(Diagnostic::ian_lint(
            path,
            props.line,
            props.column,
            RULE,
            format!("The props type `{PROPS}` is not exported."),
            "Export the props type.",
        ));
    }
    if props.span.start > component_start {
        diagnostics.push(Diagnostic::ian_lint(
            path,
            props.line,
            props.column,
            RULE,
            format!("The props type `{PROPS}` is after the component."),
            "Declare the props type before the component.",
        ));
    }
}

/// The function or the declarator of the component `name`, when the statement exports it.
fn component(file: &TsFile, statement: NodeIndex, name: &str) -> Option<NodeIndex> {
    let (declared, true) = declaration(file, statement) else {
        return None;
    };
    if let Kind::Function(function) = file.kind(declared) {
        function.name.as_ref().is_some_and(|found| found.text == name).then_some(declared)
    } else if let Kind::Variables { .. } = file.kind(declared) {
        children(file, declared)
            .find(|(_, declarator)| matches!(&declarator.kind, Kind::Declarator { declared: Declared::Name(found), .. } if found.text == name))
            .map(|(declarator, _)| declarator)
    } else {
        None
    }
}

fn first_param_type(file: &TsFile, component: NodeIndex) -> Option<NodeIndex> {
    let function = if let Kind::Declarator { init, .. } = file.kind(component) { (*init)? } else { component };
    if !matches!(file.kind(function), Kind::Function(_)) {
        return None;
    }
    let (params, _) = children(file, function).find(|(_, child)| matches!(child.kind, Kind::Params))?;
    let (_, first) = children(file, params).next()?;
    let Kind::Param { type_annotation, .. } = first.kind else {
        return None;
    };
    type_annotation
}

/// The nodes directly in the node at `index`, in the order of the source.
fn children(file: &TsFile, index: NodeIndex) -> impl Iterator<Item = (NodeIndex, &Node)> {
    let descendants = file.nodes.iter().enumerate().skip(index + 1).take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}

/// The declaration of the top-level statement at `index`, and if it is exported with `export`.
fn declaration(file: &TsFile, index: NodeIndex) -> (NodeIndex, bool) {
    if matches!(file.kind(index), Kind::Export)
        && let Some((declaration, _)) = children(file, index).next()
    {
        (declaration, true)
    } else {
        (index, false)
    }
}
