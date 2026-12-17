// `{specifier}` imports a value of a service file outside the `index.ts` of a module.
// Call the ajax function in a module, and call the module from the page. Import only a type with `import type`.
// Why a lint rule: Only a module calls the API, so the data of the API has one owner.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::{Place, in_tests};
use crate::file::ts::TsFile;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::Node;
use crate::file::ts::node::NodeIndex;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "ajax-import",
    reason: Some("Only a module calls the API, so the data of the API has one owner."),
};

const API: [&str; 3] = ["util", "ajax", "api"];

pub fn diagnose(path: &Path, file: &TsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = Place::new(path, srcs);
    let parts = place.parts();
    if in_tests(path, srcs) || matches!(parts[..], ["module", _, "index.ts"]) {
        return Vec::new();
    }
    let Some((_, folders)) = parts.split_last() else {
        return Vec::new();
    };
    let mut diagnostics = Vec::new();
    for (text, literal) in value_paths(file) {
        let target = if is_relative(text) {
            let Some(target) = resolve(folders, text) else {
                continue;
            };
            target
        } else {
            text.split('/').collect()
        };
        if !target.starts_with(&API) {
            continue;
        }
        diagnostics.push(Diagnostic::ian_lint(
            path,
            literal.line,
            literal.column,
            RULE,
            format!("`{text}` imports a value of a service file outside the `index.ts` of a module."),
            "Call the ajax function in a module, and call the module from the page. Import only a type with `import type`.",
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

/// The path and the node of each import and each export with `from` that gives a value, and of each `import("./x")`.
/// `import type {A}` and `import {type A, type B}` give no value.
fn value_paths(file: &TsFile) -> Vec<(&str, &Node)> {
    let mut paths = Vec::new();
    for (index, node) in file.nodes.iter().enumerate() {
        let literal = if let Kind::Import { is_type: false, .. } | Kind::ExportNames { from: Some(_), is_type: false } | Kind::ExportAll { is_type: false, .. } = &node.kind {
            let mut names = children(file, index).filter(|(_, child)| !matches!(child.kind, Kind::String { .. })).peekable();
            let only_types = names.peek().is_some() && names.all(|(_, child)| matches!(child.kind, Kind::ImportName { is_type: true, .. } | Kind::ExportName { is_type: true, .. }));
            if only_types {
                None
            } else {
                children(file, index).filter(|(_, child)| matches!(child.kind, Kind::String { .. })).last().map(|(literal, _)| literal)
            }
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
    use crate::rule::shared::ts::tests::with_srcs;

    fn lines(path: &str, source: &str) -> Vec<u32> {
        let found = with_srcs(Path::new(path), source, &[PathBuf::from("web/src")], diagnose);
        found.iter().map(|item| item.line).collect()
    }

    const VALUES: &str = "\
import {clientListAjax} from \"util/ajax/api/client\";
import {type ClientRequest, clientCreateAjax} from \"util/ajax/api/client\";
import * as client from \"util/ajax/api/client\";
export {clientDeleteAjax} from \"util/ajax/api/client\";
export * from \"util/ajax/api/client\";
const lazy = import(\"util/ajax/api/client\");
import \"util/ajax/api/client\";
";

    #[test]
    fn the_index_of_a_module_and_a_test_file_can_import_a_value() {
        assert!(lines("web/src/module/clients/index.ts", VALUES).is_empty());
        assert!(lines("web/tests/module/clients/index.test.ts", VALUES).is_empty());
    }

    #[test]
    fn a_type_import_and_a_different_path_pass() {
        let source = "\
import type {ClientRequest} from \"util/ajax/api/client\";
import {type ClientRequest, type ClientResponse} from \"util/ajax/api/client\";
export type {ClientRequest} from \"util/ajax/api/client\";
import {ClientTitle} from \"util/ajax/shared-type\";
import {errorKey} from \"util/ajax/error-message\";
";
        assert!(lines("web/src/page/login/context.ts", source).is_empty());
    }

    #[test]
    fn a_relative_path_is_checked() {
        assert_eq!(lines("web/src/page/login/context.ts", "import {clientListAjax} from \"../../util/ajax/api/client\";\n"), [1]);
        assert_eq!(
            lines("web/src/util/ajax/api/team.ts", "import {clientListAjax} from \"./client\";\nimport {x} from \"../shared-type\";\n"),
            [1]
        );
    }

    #[test]
    fn a_value_import_in_a_different_file_fails() {
        for path in [
            "web/src/page/login/context.ts",
            "web/src/module/clients/util.ts",
            "web/src/module/index.ts",
            "web/src/util/ajax/api/team.ts",
        ] {
            let found = with_srcs(Path::new(path), VALUES, &[PathBuf::from("web/src")], diagnose);
            let lines: Vec<_> = found.iter().map(|item| item.line).collect();
            assert_eq!(lines, [1, 2, 3, 4, 5, 6, 7], "{path}");
            assert_eq!(found[0].rule.id, "ajax-import");
            assert_eq!(found[0].problem, "`util/ajax/api/client` imports a value of a service file outside the `index.ts` of a module.");
        }
    }
}
