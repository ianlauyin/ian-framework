// `{specifier}` imports a sibling page.
// Move the shared code to a parent page folder, to `component/`, or to `util/`.
// Why a lint rule: A page stays apart from its sibling pages, so a change in one page does not break a different page.

use std::fs;
use std::path::PathBuf;

use crate::diagnostic::Diagnostic;
use crate::file::place::{Place, file_name, in_src, is_ts_name};
use crate::file::ts::TsFile;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::{Node, NodeIndex};
use crate::file_tree::FileTree;
use crate::rule::Rule;
use crate::rule::check::suppress;

pub const RULE: Rule = Rule {
    id: "page-import",
    reason: "A page stays apart from its sibling pages, so a change in one page does not break a different page.",
};

const FOLDER: &str = "page";

pub fn diagnose(files: &FileTree, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for path in files.files() {
        if !in_src(path, srcs) || !is_ts_name(file_name(path)) {
            continue;
        }
        let place = Place::new(path, srcs);
        let parts = place.parts();
        let Some((_, folders)) = parts.split_last() else {
            continue;
        };
        let [FOLDER, rest @ ..] = folders else {
            continue;
        };
        let page = pages(rest);
        if page.is_empty() {
            continue;
        }
        let Some(page_folder) = path
            .parent()
            .and_then(|dir| dir.ancestors().nth(rest.len()))
        else {
            continue;
        };
        // A file that this program cannot read or parse gets its own error from the rules for that file.
        let Ok(source) = fs::read_to_string(files.root.join(path)) else {
            continue;
        };
        let Ok(file) = TsFile::parse(path, &source) else {
            continue;
        };
        let mut found = Vec::new();
        for (text, literal) in module_paths(&file) {
            let target = if is_relative(text) {
                let Some(target) = resolve(folders, text) else {
                    continue;
                };
                target
            } else {
                text.split('/').collect()
            };
            let [FOLDER, target @ ..] = &*target else {
                continue;
            };
            let Some(at) = page
                .iter()
                .zip(pages(target))
                .position(|(own, other)| own != other)
            else {
                continue;
            };
            if at + 1 == target.len() && !files.has_dir(&page_folder.join(target.join("/"))) {
                continue;
            }
            found.push(Diagnostic::new(
                path,
                literal.line,
                literal.column,
                RULE,
                format!("`{text}` imports a sibling page."),
                "Move the shared code to a parent page folder, to `component/`, or to `util/`.",
            ));
        }
        suppress(&mut found, &source);
        diagnostics.extend(found);
    }
    diagnostics
}

fn pages<'a>(parts: &'a [&'a str]) -> &'a [&'a str] {
    let count = parts
        .iter()
        .take_while(|name| name.starts_with(|first: char| first.is_ascii_lowercase()))
        .count();
    &parts[..count]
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
fn module_paths<'f, 'a>(file: &'f TsFile<'a>) -> Vec<(&'a str, &'f Node<'a>)> {
    let mut paths = Vec::new();
    for (index, node) in file.nodes.iter().enumerate() {
        let literal = match node.kind {
            Kind::Import { .. }
            | Kind::ExportNames { from: Some(_), .. }
            | Kind::ExportAll { .. } => children(file, index)
                .filter(|(_, child)| matches!(child.kind, Kind::String { .. }))
                .last()
                .map(|(literal, _)| literal),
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
