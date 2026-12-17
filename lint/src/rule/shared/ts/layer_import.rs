// A file in `{from}` imports `{specifier}` from `{to}`.
// Move the shared code to a folder that the two folders can import.
// A component imports `moduleState`.
// Read the module state in the page, and pass the value to the component as a prop.
// Why a lint rule: The top folders are layers. A lower layer that imports a higher layer makes a cycle and cannot be used alone.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::{Place, in_tests};
use crate::file::ts::TsFile;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::Node;
use crate::file::ts::node::NodeIndex;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "layer-import",
    reason: Some("The top folders are layers. A lower layer that imports a higher layer makes a cycle and cannot be used alone."),
};

/// A file in the first folder does not import a file in the other folders.
const LAYERS: [(&str, &[&str]); 4] = [
    ("component", &["page", "module"]),
    ("util", &["component", "page", "module"]),
    ("i18n", &["component", "page", "module"]),
    ("module", &["component", "page"]),
];
const PACKAGE: &str = "ian-framework-fe";
const MODULE_STATE: &str = "moduleState";

pub fn diagnose(path: &Path, file: &TsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = Place::new(path, srcs);
    let parts = place.parts();
    let Some((_, folders)) = parts.split_last() else {
        return Vec::new();
    };
    let Some(&from) = folders.first() else {
        return Vec::new();
    };
    let Some((_, denied)) = LAYERS.iter().find(|(layer, _)| *layer == from).filter(|_| !in_tests(path, srcs)) else {
        return Vec::new();
    };
    let mut diagnostics = Vec::new();
    for (index, node) in file.nodes.iter().enumerate() {
        let literal = if let Kind::Import { .. } | Kind::ExportNames { from: Some(_), .. } | Kind::ExportAll { .. } = &node.kind {
            children(file, index).filter(|(_, child)| matches!(child.kind, Kind::String { .. })).last().map(|(literal, _)| literal)
        } else if let Kind::DynamicImport { source } = &node.kind {
            Some(*source)
        } else {
            None
        };
        let Some(literal) = literal.and_then(|literal| file.nodes.get(literal)) else {
            continue;
        };
        let Kind::String { value: text } = &literal.kind else {
            continue;
        };
        if from == "component" && text == PACKAGE && children(file, index).any(|(_, child)| matches!(&child.kind, Kind::ImportName { imported, .. } if imported == MODULE_STATE)) {
            diagnostics.push(Diagnostic::ian_lint(
                path,
                literal.line,
                literal.column,
                RULE,
                format!("A component imports `{MODULE_STATE}`."),
                "Read the module state in the page, and pass the value to the component as a prop.",
            ));
        }
        let target = if is_relative(text) {
            let Some(target) = resolve(folders, text) else {
                continue;
            };
            target
        } else {
            text.split('/').collect()
        };
        if let Some(to) = target.first().filter(|to| denied.contains(to)) {
            diagnostics.push(Diagnostic::ian_lint(
                path,
                literal.line,
                literal.column,
                RULE,
                format!("A file in `{from}` imports `{text}` from `{to}`."),
                "Move the shared code to a folder that the two folders can import.",
            ));
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::shared::ts::tests::with_srcs;

    fn problems(path: &str, source: &str) -> Vec<(u32, String)> {
        let found = with_srcs(Path::new(path), source, &[PathBuf::from("web/src")], diagnose);
        found.into_iter().map(|item| (item.line, item.problem)).collect()
    }

    #[test]
    fn an_import_of_a_lower_layer_passes() {
        let component = "import {i18n} from \"i18n\";\nimport {Icon} from \"../Icon\";\nimport {formatMoney} from \"util/money\";\nimport {Show} from \"solid-js\";\n";
        assert!(problems("web/src/component/Button/index.tsx", component).is_empty());
        let page = "import {Button} from \"component/Button\";\nimport {moduleState} from \"ian-framework-fe\";\nimport {mainPage} from \"../context\";\n";
        assert!(problems("web/src/page/login/Main/index.tsx", page).is_empty());
        let test = "import {Button} from \"component/Button\";\nimport {loginPage} from \"page/login/context\";\n";
        assert!(problems("web/tests/util/money.test.ts", test).is_empty());
    }

    #[test]
    fn an_import_of_a_higher_layer_fails() {
        let source = "import type {Store} from \"page/login/type\";\nimport {moduleState} from \"ian-framework-fe\";\nexport * from \"../../module/clients\";\n";
        assert_eq!(
            problems("web/src/component/Button/index.tsx", source),
            [
                (1, "A file in `component` imports `page/login/type` from `page`.".to_owned()),
                (2, "A component imports `moduleState`.".to_owned()),
                (3, "A file in `component` imports `../../module/clients` from `module`.".to_owned()),
            ]
        );
        let lower = "import {Button} from \"component/Button\";\nconst page = import(\"page/login/context\");\nimport {x} from \"module/clients\";\n";
        for path in ["web/src/util/money.ts", "web/src/i18n/en/index.ts"] {
            let lines = problems(path, lower);
            assert_eq!(lines.iter().map(|(line, _)| *line).collect::<Vec<_>>(), [1, 2, 3], "{path}");
        }
        let found = problems("web/src/module/clients/index.ts", lower);
        assert_eq!(found.iter().map(|(line, _)| *line).collect::<Vec<_>>(), [1, 2]);
    }
}
