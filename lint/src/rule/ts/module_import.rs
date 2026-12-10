// `{specifier}` imports a module outside `index.tsx` and `module/index.ts`.
// Use the module through `this.modules` in a page context or a module, or read its store with `moduleState`. Only `index.tsx` in the src folder and `index.ts` in the module folder import a module.
// Why a lint rule: Only a page reaches a module, so a component cannot call a module directly.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::{Place, in_tests};
use crate::file::ts::TsFile;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::Node;
use crate::file::ts::node::NodeIndex;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "module-import",
    reason: "Only a page reaches a module, so a component cannot call a module directly.",
};

const FOLDER: &str = "module";
const ENTRY: &str = "index.tsx";
const MODULE_ENTRY: &str = "module/index.ts";

pub fn diagnose(path: &Path, file: &TsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = Place::new(path, srcs);
    if in_tests(path, srcs) || place.is_file(ENTRY) || place.is_file(MODULE_ENTRY) {
        return Vec::new();
    }
    let parts = place.parts();
    let Some((_, folders)) = parts.split_last() else {
        return Vec::new();
    };
    let own = match folders {
        [FOLDER, name, ..] => Some(*name),
        _ => None,
    };
    let mut diagnostics = Vec::new();
    for (text, literal) in module_paths(file, false) {
        let target = if is_relative(text) {
            let Some(target) = resolve(folders, text) else {
                continue;
            };
            target
        } else {
            text.split('/').collect()
        };
        let [FOLDER, rest @ ..] = &*target else {
            continue;
        };
        if own.is_some() && rest.first().copied() == own {
            continue;
        }
        diagnostics.push(Diagnostic::new(path, literal.line, literal.column, RULE, format!("`{text}` imports a module outside `{ENTRY}` and `{MODULE_ENTRY}`."),
            format!("Use the module through `this.modules` in a page context or a module, or read its store with `moduleState`. Only `{ENTRY}` in the src folder and `{MODULE_ENTRY}` import a module."),));
    }
    diagnostics
}

fn is_relative(specifier: &str) -> bool {
    specifier == "."
        || specifier == ".."
        || specifier.starts_with("./")
        || specifier.starts_with("../")
}

fn resolve<'a>(folders: &[&'a str], specifier: &'a str) -> Option<Vec<&'a str>> {
    let mut target = folders.to_vec();
    for part in specifier.split('/') {
        match part {
            "." | "" => {}
            ".." => {
                target.pop()?;
            }
            _ => target.push(part),
        }
    }
    Some(target)
}

/// The nodes directly in the node at `index`, in the order of the source.
fn children<'f, 'a>(
    file: &'f TsFile<'a>,
    index: NodeIndex,
) -> impl Iterator<Item = (NodeIndex, &'f Node<'a>)> {
    let descendants = file
        .nodes
        .iter()
        .enumerate()
        .skip(index + 1)
        .take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}

/// The path and the node of each import, each export with `from`, and each `import("./x")`.
fn module_paths<'f, 'a>(file: &'f TsFile<'a>, with_types: bool) -> Vec<(&'a str, &'f Node<'a>)> {
    let mut paths = Vec::new();
    for (index, node) in file.nodes.iter().enumerate() {
        let literal = match node.kind {
            Kind::Import { is_type, .. }
            | Kind::ExportNames {
                from: Some(_),
                is_type,
            }
            | Kind::ExportAll { is_type, .. }
                if with_types || !is_type =>
            {
                children(file, index)
                    .filter(|(_, child)| matches!(child.kind, Kind::String { .. }))
                    .last()
                    .map(|(literal, _)| literal)
            }
            Kind::DynamicImport { source } => Some(source),
            _ => None,
        };
        if let Some(literal) = literal
            && let Kind::String { value } = file.nodes[literal].kind
        {
            paths.push((value, &file.nodes[literal]));
        }
    }
    paths
}
