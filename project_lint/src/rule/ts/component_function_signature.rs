// The first parameter of the component `{name}` does not have the name `props`.
// Name the parameter `props`, and read each prop as `props.name`.
// The component `{name}` does not have the return type `JSX.Element`.
// Add the return type `JSX.Element`.
// The file exports a second function `{name}`.
// Move the function to its own file.
// Why a lint rule: A prop that is read from `props` stays reactive, and a file with one exported component has the name of that component.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::case::NameCase;
use crate::file::place::{file_name, in_tests};
use crate::file::ts::ParsedTypeScriptFile;
use crate::file::ts::kind::TsNodeKind;
use crate::file::ts::node::NodeIndex;
use crate::file::ts::node::TsNode;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "component-function-signature",
    reason: Some("A prop that is read from `props` stays reactive, and a file with one exported component has the name of that component."),
};

const PROPS: &str = "props";
const ELEMENT: &str = "JSX.Element";

pub fn diagnose(path: &Path, file: &ParsedTypeScriptFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if !file_name(path).ends_with(".tsx") || in_tests(path, srcs) {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    let mut exported_functions = 0;
    for (statement, node) in children(file, 0) {
        let (declaration, exported) = if matches!(node.kind, TsNodeKind::Export) {
            let Some((declaration, _)) = children(file, statement).next() else {
                continue;
            };
            (declaration, true)
        } else {
            (statement, false)
        };
        let TsNodeKind::Function(function) = file.kind(declaration) else {
            continue;
        };
        let Some(name) = function.name.as_ref().map(|name| name.text.as_str()) else {
            continue;
        };
        if exported {
            exported_functions += 1;
            if exported_functions > 1 {
                diagnostics.push(Diagnostic::ian_project_lint(
                    path,
                    node.line,
                    node.column,
                    RULE,
                    format!("The file exports a second function `{name}`."),
                    "Move the function to its own file.",
                ));
            }
        }
        // A component has a name in `PascalCase`.
        if !NameCase::PascalCase.matches(name) {
            continue;
        }
        let first_param = children(file, declaration)
            .find(|(_, child)| matches!(child.kind, TsNodeKind::Params))
            .and_then(|(params, _)| children(file, params).next());
        if let Some((_, param)) = first_param
            && !matches!(&param.kind, TsNodeKind::Param { name: param_name, .. } if param_name == PROPS)
        {
            diagnostics.push(Diagnostic::ian_project_lint(
                path,
                param.line,
                param.column,
                RULE,
                format!("The first parameter of the component `{name}` does not have the name `{PROPS}`."),
                format!("Name the parameter `{PROPS}`, and read each prop as `{PROPS}.name`."),
            ));
        }
        let return_type = function.return_type.map(|return_type| file.kind(return_type));
        if !matches!(return_type, Some(TsNodeKind::TypeReference { name: type_name }) if type_name == ELEMENT) {
            diagnostics.push(Diagnostic::ian_project_lint(
                path,
                node.line,
                node.column,
                RULE,
                format!("The component `{name}` does not have the return type `{ELEMENT}`."),
                format!("Add the return type `{ELEMENT}`."),
            ));
        }
    }
    diagnostics
}

/// The nodes directly in the node at `index`, in the order of the source.
fn children(file: &ParsedTypeScriptFile, index: NodeIndex) -> impl Iterator<Item = (NodeIndex, &TsNode)> {
    let descendants = file.nodes.iter().enumerate().skip(index + 1).take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::ts::tests::with_srcs;

    fn problems(path: &str, source: &str) -> Vec<(u32, String)> {
        with_srcs(Path::new(path), source, &[PathBuf::from("web/src")], diagnose)
            .into_iter()
            .map(|item| (item.line, item.problem))
            .collect()
    }

    #[test]
    fn a_component_with_props_and_the_return_type_passes() {
        let source = "\
export function Button(props: Props): JSX.Element {
    return <button>{props.label}</button>;
}
function Part(): JSX.Element {
    return <span />;
}
function label(value: string): string {
    return value;
}
";
        assert!(problems("web/src/component/Button/index.tsx", source).is_empty());
    }

    #[test]
    fn a_file_that_is_not_a_tsx_source_file_is_not_checked() {
        let source = "export function Make({id}: Props) {}\nexport function other() {}\n";
        assert!(problems("web/src/util/make.ts", source).is_empty());
        assert!(problems("web/tests/Make.test.tsx", source).is_empty());
    }

    #[test]
    fn a_component_with_a_different_parameter_or_return_type_or_a_second_export_fails() {
        let source = "\
export function Button({label}: Props) {
    return <button>{label}</button>;
}
export function Other(options: Props): Element {
    return <span />;
}
";
        assert_eq!(
            problems("web/src/component/Button/index.tsx", source),
            [
                (1, "The first parameter of the component `Button` does not have the name `props`.".to_owned()),
                (1, "The component `Button` does not have the return type `JSX.Element`.".to_owned()),
                (4, "The file exports a second function `Other`.".to_owned()),
                (4, "The first parameter of the component `Other` does not have the name `props`.".to_owned()),
                (4, "The component `Other` does not have the return type `JSX.Element`.".to_owned()),
            ]
        );
    }
}
