// The file has no exported function with a name that starts with `{name}` and ends with `Ajax`.
// The function `{found}` does not have a name that starts with `{name}` and ends with `Ajax`.
// Name the function from the path of the file and the name of the handler, and end the name with `Ajax`.
// Why a lint rule: The name of a call gives its handler file and its handler.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::ts::TsFile;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::Node;
use crate::file::ts::node::NodeIndex;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "ajax-name",
    reason: Some("The name of a call gives its handler file and its handler."),
};

const SUFFIX: &str = "Ajax";
const FIX: &str = "Name the function from the path of the file and the name of the handler, and end the name with `Ajax`.";

pub fn diagnose(path: &Path, file: &TsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = Place::new(path, srcs);
    let parts = place.parts();
    let ["util", "ajax", "api", rest @ ..] = &*parts else {
        return Vec::new();
    };
    if rest.is_empty() {
        return Vec::new();
    }
    let prefix = lower_first(&pascal_case(rest));
    let mut diagnostics = Vec::new();
    let mut has_function = false;
    for (function, statement, exported) in declarations(file) {
        let Kind::Function(function) = file.kind(function) else {
            continue;
        };
        let Some(name) = function.name.as_ref().filter(|_| exported && !function.is_arrow) else {
            continue;
        };
        has_function = true;
        let name = name.text.as_str();
        let handler = name.strip_prefix(prefix.as_str()).and_then(|tail| tail.strip_suffix(SUFFIX));
        if !handler.is_some_and(|handler| !handler.starts_with(char::is_lowercase)) {
            diagnostics.push(Diagnostic::ian_lint(
                path,
                statement.line,
                statement.column,
                RULE,
                format!("The function `{name}` does not have a name that starts with `{prefix}` and ends with `{SUFFIX}`."),
                FIX,
            ));
        }
    }
    if !has_function {
        diagnostics.push(Diagnostic::ian_lint(
            path,
            1,
            1,
            RULE,
            format!("The file has no exported function with a name that starts with `{prefix}` and ends with `{SUFFIX}`."),
            FIX,
        ));
    }
    diagnostics
}

fn pascal_case(parts: &[&str]) -> String {
    let mut out = String::new();
    for part in parts {
        let part = part.split('.').next().unwrap_or(part);
        for word in part.split(['-', '_']) {
            let mut chars = word.chars();
            let Some(first) = chars.next() else {
                continue;
            };
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

fn lower_first(name: &str) -> String {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    first.to_lowercase().chain(chars).collect()
}

/// The nodes directly in the node at `index`, in the order of the source.
fn children(file: &TsFile, index: NodeIndex) -> impl Iterator<Item = (NodeIndex, &Node)> {
    let descendants = file.nodes.iter().enumerate().skip(index + 1).take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}

/// The top-level declarations, and if each is exported with `export`.
fn declarations(file: &TsFile) -> impl Iterator<Item = (NodeIndex, &Node, bool)> {
    children(file, 0).filter_map(move |(index, node)| {
        if matches!(node.kind, Kind::Export) {
            children(file, index).next().map(|(declaration, exported)| (declaration, exported, true))
        } else {
            Some((index, node, false))
        }
    })
}
