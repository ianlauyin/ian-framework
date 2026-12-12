// `{specifier}` imports a sibling page.
// Move the shared code to a parent page folder, to `component/`, or to `util/`.
// `{specifier}` imports the context of a child page.
// Hold the value in the state of this page, and let the child page read it.
// Why a lint rule: A page stays apart from its sibling pages and from the context of its child pages, so a change in one page does not break a different page.

use std::path::PathBuf;

use crate::diagnostic::Diagnostic;
use crate::file::File;
use crate::file::place::{Place, in_src};
use crate::file::ts::TsFile;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::{Node, NodeIndex};
use crate::file_tree::FileTree;
use crate::rule::Rule;
use crate::rule::check::suppress;

pub const RULE: Rule = Rule {
    id: "page-import",
    reason: Some("A page stays apart from its sibling pages and from the context of its child pages, so a change in one page does not break a different page."),
};

const FOLDER: &str = "page";

pub fn diagnose(files: &FileTree, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for (path, file) in files.files() {
        let File::Ts { source, ts: file } = file else {
            continue;
        };
        if !in_src(path, srcs) {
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
        let Some(page_folder) = path.parent().and_then(|dir| dir.ancestors().nth(rest.len())) else {
            continue;
        };
        let mut found = Vec::new();
        for (text, literal) in module_paths(file) {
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
            let Some(at) = page.iter().zip(pages(target)).position(|(own, other)| own != other) else {
                if let [.., "context" | "type"] = target
                    && target.len() > page.len() + 1
                    && pages(target).len() == target.len()
                {
                    found.push(Diagnostic::ian_lint(
                        path,
                        literal.line,
                        literal.column,
                        RULE,
                        format!("`{text}` imports the context of a child page."),
                        "Hold the value in the state of this page, and let the child page read it.",
                    ));
                }
                continue;
            };
            if at + 1 == target.len() && !files.has_dir(&page_folder.join(target.join("/"))) {
                continue;
            }
            found.push(Diagnostic::ian_lint(
                path,
                literal.line,
                literal.column,
                RULE,
                format!("`{text}` imports a sibling page."),
                "Move the shared code to a parent page folder, to `component/`, or to `util/`.",
            ));
        }
        suppress(&mut found, source);
        diagnostics.extend(found);
    }
    diagnostics
}

fn pages<'a>(parts: &'a [&'a str]) -> &'a [&'a str] {
    let count = parts.iter().take_while(|name| name.starts_with(|first: char| first.is_ascii_lowercase())).count();
    parts.get(..count).unwrap_or_default()
}

fn is_relative(specifier: &str) -> bool {
    specifier == "." || specifier == ".." || specifier.starts_with("./") || specifier.starts_with("../")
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
fn children(file: &TsFile, index: NodeIndex) -> impl Iterator<Item = (NodeIndex, &Node)> {
    let descendants = file.nodes.iter().enumerate().skip(index + 1).take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}

/// The path and the node of each import, each export with `from`, and each `import("./x")`.
fn module_paths(file: &TsFile) -> Vec<(&str, &Node)> {
    let mut paths = Vec::new();
    for (index, node) in file.nodes.iter().enumerate() {
        let literal = if let Kind::Import { .. } | Kind::ExportNames { from: Some(_), .. } | Kind::ExportAll { .. } = &node.kind {
            children(file, index).filter(|(_, child)| matches!(child.kind, Kind::String { .. })).last().map(|(literal, _)| literal)
        } else if let Kind::DynamicImport { source } = &node.kind {
            Some(*source)
        } else {
            None
        };
        if let Some(literal) = literal.and_then(|literal| file.nodes.get(literal))
            && let Kind::String { value } = &literal.kind
        {
            paths.push((value.as_str(), literal));
        }
    }
    paths
}
