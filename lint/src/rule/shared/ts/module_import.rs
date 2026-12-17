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
    reason: Some("Only a page reaches a module, so a component cannot call a module directly."),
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
        diagnostics.push(Diagnostic::ian_lint(
            path,
            literal.line,
            literal.column,
            RULE,
            format!("`{text}` imports a module outside `{ENTRY}` and `{MODULE_ENTRY}`."),
            format!(
                "Use the module through `this.modules` in a page context or a module, or read its store with `moduleState`. Only `{ENTRY}` in the src folder and `{MODULE_ENTRY}` import a module."
            ),
        ));
    }
    diagnostics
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
fn module_paths(file: &TsFile, with_types: bool) -> Vec<(&str, &Node)> {
    let mut paths = Vec::new();
    for (index, node) in file.nodes.iter().enumerate() {
        let literal = if let Kind::Import { is_type, .. } | Kind::ExportNames { from: Some(_), is_type } | Kind::ExportAll { is_type, .. } = &node.kind
            && (with_types || !*is_type)
        {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::Diagnostic;
    use crate::rule::shared::ts::tests::with_srcs;
    use std::path::{Path, PathBuf};

    fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
        with_srcs(Path::new(path), source, &[PathBuf::from("web/src")], diagnose)
    }

    #[test]
    fn the_index_in_the_src_folder_passes() {
        let source = "\
import \"module/account\";
import {cartModule} from \"./module/cart\";
";
        assert!(diagnostics("web/src/index.tsx", source).is_empty());
    }

    #[test]
    fn the_index_in_the_module_folder_passes() {
        let source = "\
import {AccountModule} from \"./account\";
import {CartModule} from \"module/cart\";
";
        assert!(diagnostics("web/src/module/index.ts", source).is_empty());
    }

    #[test]
    fn a_file_in_the_same_module_passes() {
        let source = "\
import type {AccountStore} from \"./types\";
import {format} from \"module/account/format\";
";
        assert!(diagnostics("web/src/module/account/index.ts", source).is_empty());
    }

    #[test]
    fn a_type_import_passes() {
        let source = "\
import type {AccountStore} from \"module/account/types\";
export type {AccountStore} from \"module/account/types\";
export type * from \"module/account/types\";
";
        assert!(diagnostics("web/src/page/login/context.ts", source).is_empty());
    }

    #[test]
    fn an_import_of_a_different_folder_passes() {
        let source = "\
import {format} from \"util/format\";
import {Card} from \"component/Card\";
import {Module} from \"ian-framework-fe\";
import {modulePath} from \"module-path\";
import {loginPage} from \"../context\";
";
        assert!(diagnostics("web/src/page/login/Main/index.tsx", source).is_empty());
    }

    #[test]
    fn an_import_of_a_module_in_a_different_file_fails() {
        let source = "\
import {accountModule} from \"module/account\";
export {cartModule} from \"module/cart\";
export * from \"../../../module/cart\";
import \"../../../module\";
const lazy = import(\"module/account\");
";
        let found = diagnostics("web/src/page/login/Main/index.tsx", source);
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, [1, 2, 3, 4, 5]);
        assert_eq!(found[0].rule.id, "module-import");
        assert_eq!(found[0].problem, "`module/account` imports a module outside `index.tsx` and `module/index.ts`.");
        assert_eq!(
            found[0].fix.as_deref().unwrap_or_default(),
            "Use the module through `this.modules` in a page context or a module, or read its store with `moduleState`. Only `index.tsx` in the src folder and `module/index.ts` import a module."
        );
    }

    #[test]
    fn a_different_module_and_a_nested_index_fail() {
        assert_eq!(diagnostics("web/src/module/account/index.ts", "import {cartModule} from \"../cart\";\n").len(), 1);
        assert_eq!(diagnostics("web/src/page/index.tsx", "import {cartModule} from \"module/cart\";\n").len(), 1);
        assert_eq!(diagnostics("web/src/App.tsx", "import {cartModule} from \"./module/cart\";\n").len(), 1);
    }

    #[test]
    fn a_relative_path_out_of_the_src_folder_passes() {
        assert!(diagnostics("web/src/page/login/context.ts", "import {x} from \"../../../../module/account\";\n").is_empty());
    }

    #[test]
    fn a_test_file_passes() {
        assert!(diagnostics("web/tests/module/account/index.test.ts", "import {AccountModule} from \"module/account\";\n").is_empty());
    }
}
