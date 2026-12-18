// `{specifier}` imports a sibling page.
// Move the shared code to a parent page folder, to `component/`, or to `util/`.
// Why a lint rule: A page stays apart from its sibling pages, so a change in one page does not break a different page.

use std::path::PathBuf;

use crate::diagnostic::Diagnostic;
use crate::file::ParsedSourceFile;
use crate::file::place::{PackageRelativePath, in_src};
use crate::file::ts::ParsedTypeScriptFile;
use crate::file::ts::kind::TsNodeKind;
use crate::file::ts::node::{NodeIndex, TsNode};
use crate::file_tree::SourceFileIndex;
use crate::rule::Rule;
use crate::rule::check::apply_inline_suppressions;

pub const RULE: Rule = Rule {
    id: "no-sibling-page-import",
    reason: Some("A page stays apart from its sibling pages, so a change in one page does not break a different page."),
};

const FOLDER: &str = "page";

pub fn diagnose(files: &SourceFileIndex, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for (path, file) in files.files() {
        let ParsedSourceFile::Ts { source, ts: file } = file else {
            continue;
        };
        if !in_src(path, srcs) {
            continue;
        }
        let place = PackageRelativePath::new(path, srcs);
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
                continue;
            };
            if at + 1 == target.len() && !files.has_indexed_files_below(&page_folder.join(target.join("/"))) {
                continue;
            }
            found.push(Diagnostic::ian_project_lint(
                path,
                literal.line,
                literal.column,
                RULE,
                format!("`{text}` imports a sibling page."),
                "Move the shared code to a parent page folder, to `component/`, or to `util/`.",
            ));
        }
        apply_inline_suppressions(&mut found, source);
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
fn children(file: &ParsedTypeScriptFile, index: NodeIndex) -> impl Iterator<Item = (NodeIndex, &TsNode)> {
    let descendants = file.nodes.iter().enumerate().skip(index + 1).take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}

/// The path and the node of each import, each export with `from`, and each `import("./x")`.
fn module_paths(file: &ParsedTypeScriptFile) -> Vec<(&str, &TsNode)> {
    let mut paths = Vec::new();
    for (index, node) in file.nodes.iter().enumerate() {
        let literal = if let TsNodeKind::Import { .. } | TsNodeKind::ExportNames { from: Some(_), .. } | TsNodeKind::ExportAll { .. } = &node.kind {
            children(file, index)
                .filter(|(_, child)| matches!(child.kind, TsNodeKind::String { .. }))
                .last()
                .map(|(literal, _)| literal)
        } else if let TsNodeKind::DynamicImport { source } = &node.kind {
            Some(*source)
        } else {
            None
        };
        if let Some(literal) = literal.and_then(|literal| file.nodes.get(literal))
            && let TsNodeKind::String { value } = &literal.kind
        {
            paths.push((value.as_str(), literal));
        }
    }
    paths
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::Diagnostic;
    use crate::rule::cross_file::tests::tree_of;
    use std::path::PathBuf;

    fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
        diagnostics_with(path, source, &[])
    }

    /// The tree has the file at `path` and an empty file at each path of `others`.
    fn diagnostics_with(path: &str, source: &str, others: &[&str]) -> Vec<Diagnostic> {
        let mut files: Vec<_> = others.iter().map(|other| (*other, "")).collect();
        files.push((path, source));
        diagnose(&tree_of(&files), &[PathBuf::from("web/src")])
    }

    #[test]
    fn a_parent_page_and_the_same_page_pass() {
        let source = "\
import {shared} from \"../shared\";
import {LoginPage} from \"../controller\";
import {Form} from \"./Form\";
import {Field} from \"page/account/login/Form/Field\";
import {accountPage} from \"page/account/controller\";
import {x} from \"../..\";
export * from \"../../types\";
";
        assert!(diagnostics("web/src/page/account/login/index.tsx", source).is_empty());
    }

    #[test]
    fn a_child_page_and_a_different_folder_pass() {
        let source = "\
import {Detail} from \"./detail\";
import {format} from \"util/format\";
import {Card} from \"component/Card\";
import {PageController} from \"ian-framework-frontend\";
";
        assert!(diagnostics("web/src/page/account/index.tsx", source).is_empty());
        assert!(diagnostics("web/src/page/index.tsx", "import {Account} from \"./account\";\nimport {Login} from \"page/login\";\n").is_empty());
    }

    #[test]
    fn a_component_folder_of_the_root_page_imports_each_page() {
        let source = "\
import {mainPage} from \"../controller\";
import {Account} from \"../account/Main\";
const lazy = import(\"../order/detail/Main\");
";
        assert!(diagnostics("web/src/page/Main/Router.tsx", source).is_empty());
    }

    #[test]
    fn a_component_folder_of_a_parent_page_passes() {
        let source = "\
import {Header} from \"../../Main/Header\";
import {Dialog} from \"page/order/Main/Dialog\";
";
        assert!(diagnostics("web/src/page/order/detail/Main/index.tsx", source).is_empty());
    }

    #[test]
    fn a_component_folder_of_a_sibling_page_fails() {
        assert_eq!(diagnostics("web/src/page/order/detail/Main/index.tsx", "import {Header} from \"../../list/Main/Header\";\n").len(), 1);
    }

    #[test]
    fn a_file_outside_the_page_folder_passes() {
        assert!(diagnostics("web/src/component/Card/index.tsx", "import {Login} from \"page/login\";\n").is_empty());
    }

    #[test]
    fn a_sibling_page_fails() {
        let source = "\
import {Signup} from \"../signup/index\";
export {signupPage} from \"page/account/signup/controller\";
export * from \"../../order/types\";
import type {Order} from \"page/order/types\";
const lazy = import(\"../signup/Form\");
";
        let found = diagnostics("web/src/page/account/login/index.tsx", source);
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, [1, 2, 3, 4, 5]);
        assert_eq!(found[0].rule.id, "no-sibling-page-import");
        assert_eq!(found[0].problem, "`../signup/index` imports a sibling page.");
        assert_eq!(
            found[0].fix.as_deref().unwrap_or_default(),
            "Move the shared code to a parent page folder, to `component/`, or to `util/`."
        );
    }

    #[test]
    fn a_sibling_page_folder_fails_and_a_parent_file_passes() {
        let source = "\
import {Signup} from \"../signup\";
import {shared} from \"../shared\";
import {Order} from \"page/order\";
";
        let others = ["web/src/page/account/signup/index.tsx", "web/src/page/account/shared.ts"];
        let found = diagnostics_with("web/src/page/account/login/index.tsx", source, &others);
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, [1]);
    }

    #[test]
    fn an_ignore_comment_stops_the_rule() {
        let source = "\
// ian-project-lint-ignore no-sibling-page-import: the reason
import {Signup} from \"../signup/index\";
";
        assert!(diagnostics("web/src/page/account/login/index.tsx", source).is_empty());
    }

    #[test]
    fn a_relative_path_out_of_the_src_folder_passes() {
        assert!(diagnostics("web/src/page/login/controller.ts", "import {x} from \"../../../../page/order/types\";\n").is_empty());
    }
}
