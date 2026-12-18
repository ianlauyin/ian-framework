// The file has no named export `{name}`.
// Export the component with the name of its folder.
// Export the component with the name of its file.
// Export the component with the name of its page.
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
use crate::file::case::NameCase;
use crate::file::place::PackageRelativePath;
use crate::file::ts::ParsedTypeScriptFile;
use crate::file::ts::declared::DeclarationKind;
use crate::file::ts::kind::TsNodeKind;
use crate::file::ts::node::NodeIndex;
use crate::file::ts::node::TsNode;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "component-entry-shape",
    reason: Some(
        "The folder name gives the component name, and each component has the same name for its props type. An exported props type before the component lets a caller read the props first and import them.",
    ),
};

const PROPS: &str = "Props";
/// The folder of the outermost component of a page. The outermost component of the root page has this name.
const MAIN: &str = "Main";

pub fn diagnose(path: &Path, file: &ParsedTypeScriptFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = PackageRelativePath::new(path, srcs);
    let parts = place.parts();
    let Some((component_name, fix, checks_props)) = component_name(&parts) else {
        return Vec::new();
    };
    let mut diagnostics = Vec::new();
    let Some((start, component)) = children(file, 0).find_map(|(statement, node)| component(file, statement, &component_name).map(|component| (node.span.start, component))) else {
        diagnostics.push(Diagnostic::ian_project_lint(path, 1, 1, RULE, format!("The file has no named export `{component_name}`."), fix));
        return diagnostics;
    };
    if !checks_props {
        return diagnostics;
    }
    let Some(props_type) = first_param_type(file, component) else {
        return diagnostics;
    };
    let Some(props) = file.nodes.get(props_type) else {
        return diagnostics;
    };
    let type_name = if let TsNodeKind::TypeReference { name } = &props.kind { Some(name) } else { None };
    if type_name.is_some_and(|name| name == PROPS) {
        check_props(&mut diagnostics, path, file, start);
    } else if let Some(name) = type_name.filter(|name| !name.contains('.')) {
        diagnostics.push(Diagnostic::ian_project_lint(
            path,
            props.line,
            props.column,
            RULE,
            format!("The props type `{name}` does not have the name `{PROPS}`."),
            format!("Name the props type `{PROPS}`."),
        ));
    } else {
        diagnostics.push(Diagnostic::ian_project_lint(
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

/// The name of the component of a file, the fix for a file with no export of that name, and if the props type is
/// checked. The props type of a component of a page is not checked.
///
/// In `component`, the name of an `index.tsx` is the name of its folder. In `page`, the name of a different file is the
/// name of the file, and the name of the `index.tsx` of a page or of its `Main` folder is the name of the page.
fn component_name(parts: &[&str]) -> Option<(String, &'static str, bool)> {
    const BY_FOLDER: &str = "Export the component with the name of its folder.";
    match parts {
        ["component", .., folder, "index.tsx"] => Some(((*folder).to_owned(), BY_FOLDER, true)),
        ["page", folders @ .., file] => {
            let name = file.strip_suffix(".tsx")?;
            if name != "index" {
                return Some((name.to_owned(), "Export the component with the name of its file.", false));
            }
            let is_page = |folder: &&str| folder.starts_with(|first: char| first.is_ascii_lowercase());
            match folders.last() {
                Some(folder) if *folder != MAIN && !is_page(folder) => Some(((*folder).to_owned(), BY_FOLDER, false)),
                _ => {
                    let page = folders.iter().take_while(|folder| is_page(folder)).last();
                    let page_name = page.map_or_else(|| MAIN.to_owned(), |page| NameCase::PascalCase.convert(page));
                    Some((page_name, "Export the component with the name of its page.", false))
                }
            }
        }
        _ => None,
    }
}

fn check_props(diagnostics: &mut Vec<Diagnostic>, path: &Path, file: &ParsedTypeScriptFile, component_start: u32) {
    let props = children(file, 0).find_map(|(statement, node)| {
        let (declared, exported) = declaration(file, statement);
        let TsNodeKind::TypeDeclaration { name, is_interface, .. } = file.kind(declared) else {
            return None;
        };
        (name == PROPS).then_some((node, exported, *is_interface))
    });
    let Some((props, exported, is_interface)) = props else {
        return;
    };
    if !is_interface {
        diagnostics.push(Diagnostic::ian_project_lint(
            path,
            props.line,
            props.column,
            RULE,
            format!("The props type `{PROPS}` is not an interface."),
            "Declare the props type as an interface.",
        ));
    }
    if !exported {
        diagnostics.push(Diagnostic::ian_project_lint(
            path,
            props.line,
            props.column,
            RULE,
            format!("The props type `{PROPS}` is not exported."),
            "Export the props type.",
        ));
    }
    if props.span.start > component_start {
        diagnostics.push(Diagnostic::ian_project_lint(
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
fn component(file: &ParsedTypeScriptFile, statement: NodeIndex, name: &str) -> Option<NodeIndex> {
    let (declared, true) = declaration(file, statement) else {
        return None;
    };
    if let TsNodeKind::Function(function) = file.kind(declared) {
        function.name.as_ref().is_some_and(|found| found.text == name).then_some(declared)
    } else if let TsNodeKind::Variables { .. } = file.kind(declared) {
        children(file, declared)
            .find(|(_, declarator)| matches!(&declarator.kind, TsNodeKind::Declarator { declared: DeclarationKind::Name(found), .. } if found.text == name))
            .map(|(declarator, _)| declarator)
    } else {
        None
    }
}

fn first_param_type(file: &ParsedTypeScriptFile, component: NodeIndex) -> Option<NodeIndex> {
    let function = if let TsNodeKind::Declarator { init, .. } = file.kind(component) { (*init)? } else { component };
    if !matches!(file.kind(function), TsNodeKind::Function(_)) {
        return None;
    }
    let (params, _) = children(file, function).find(|(_, child)| matches!(child.kind, TsNodeKind::Params))?;
    let (_, first) = children(file, params).next()?;
    let TsNodeKind::Param { type_annotation, .. } = first.kind else {
        return None;
    };
    type_annotation
}

/// The nodes directly in the node at `index`, in the order of the source.
fn children(file: &ParsedTypeScriptFile, index: NodeIndex) -> impl Iterator<Item = (NodeIndex, &TsNode)> {
    let descendants = file.nodes.iter().enumerate().skip(index + 1).take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}

/// The declaration of the top-level statement at `index`, and if it is exported with `export`.
fn declaration(file: &ParsedTypeScriptFile, index: NodeIndex) -> (NodeIndex, bool) {
    if matches!(file.kind(index), TsNodeKind::Export)
        && let Some((declaration, _)) = children(file, index).next()
    {
        (declaration, true)
    } else {
        (index, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::Diagnostic;
    use crate::rule::ts::tests::with_srcs;
    use std::path::{Path, PathBuf};

    fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
        with_srcs(Path::new(path), source, &[PathBuf::from("web/src")], diagnose)
    }

    #[test]
    fn a_component_with_the_name_of_its_folder_passes() {
        let function = "\
export interface Props {
    children: string;
}

export function Button(props: Props) {
    return props.children;
}
";
        let arrow_interface = "export interface Props {\n    children: string;\n}\n\nexport const Button = (props: Props) => props.children;\n";
        let imported = "import type {Props} from \"./types\";\nexport function Button(props: Props) {}\n";
        let generic = "export const Button = (props: Props<string>) => props.children;\n";
        let none = "export function Button() {}\n";
        for source in [function, arrow_interface, imported, generic, none] {
            assert!(diagnostics("web/src/component/Button/index.tsx", source).is_empty());
        }
        assert!(diagnostics("web/src/component/Dialog/Button/index.tsx", function).is_empty());
    }

    #[test]
    fn a_file_that_is_not_the_index_of_a_component_passes() {
        let source = "export function Other(props: OtherProps) {}\n";
        for path in ["web/src/component/Button/part.tsx", "web/src/module/login/Main/index.tsx", "web/src/page/login/controller.ts"] {
            assert!(diagnostics(path, source).is_empty());
        }
    }

    #[test]
    fn a_component_of_a_page_has_the_name_of_its_file_its_folder_or_its_page() {
        let cases = [
            ("web/src/page/login/Main/BackButton.tsx", "BackButton"),
            ("web/src/page/login/Main/Form/index.tsx", "Form"),
            ("web/src/page/login/Main/index.tsx", "Login"),
            ("web/src/page/user-layout/client-detail/Main/index.tsx", "ClientDetail"),
            ("web/src/page/user-layout/home/index.tsx", "Home"),
            ("web/src/page/Main/index.tsx", "Main"),
            ("web/src/page/Main/Toast/index.tsx", "Toast"),
        ];
        for (path, name) in cases {
            assert!(diagnostics(path, &format!("export function {name}(): JSX.Element {{}}\n")).is_empty(), "{path}");
            let found = diagnostics(path, "export function Other(): JSX.Element {}\n");
            assert_eq!(found.len(), 1, "{path}");
            assert_eq!(found[0].problem, format!("The file has no named export `{name}`."));
        }
        let found = diagnostics("web/src/page/login/Main/index.tsx", "export function Main() {}\n");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Export the component with the name of its page.");
        assert!(diagnostics("web/src/page/login/Main/BackButton.tsx", "export function BackButton(props: {id: string}) {}\n").is_empty());
        let by_file = diagnostics("web/src/page/login/Main/BackButton.tsx", "export function Main() {}\n");
        assert_eq!(by_file[0].fix.as_deref().unwrap_or_default(), "Export the component with the name of its file.");
    }

    #[test]
    fn a_component_with_a_different_name_fails() {
        let source = "export function Other() {}\nfunction Button() {}\n";
        let found = diagnostics("web/src/component/Button/index.tsx", source);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 1);
        assert_eq!(found[0].rule.id, "component-entry-shape");
        assert_eq!(found[0].problem, "The file has no named export `Button`.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Export the component with the name of its folder.");
    }

    #[test]
    fn a_props_type_with_a_different_name_fails() {
        let source = "export function Button(props: ButtonProps) {}\n";
        let found = diagnostics("web/src/component/Button/index.tsx", source);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].column, 31);
        assert_eq!(found[0].problem, "The props type `ButtonProps` does not have the name `Props`.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Name the props type `Props`.");
    }

    #[test]
    fn a_props_type_that_is_not_exported_fails() {
        let source = "interface Props {\n    children: string;\n}\n\nexport function Button(props: Props) {}\n";
        let found = diagnostics("web/src/component/Button/index.tsx", source);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 1);
        assert_eq!(found[0].rule.id, "component-entry-shape");
        assert_eq!(found[0].problem, "The props type `Props` is not exported.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Export the props type.");
    }

    #[test]
    fn a_props_type_after_the_component_fails() {
        let source = "export function Button(props: Props) {}\n\nexport interface Props {\n    children: string;\n}\n";
        let found = diagnostics("web/src/component/Button/index.tsx", source);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 3);
        assert_eq!(found[0].problem, "The props type `Props` is after the component.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Declare the props type before the component.");
    }

    #[test]
    fn a_private_props_alias_after_the_component_gives_three_errors() {
        let source = "export const Button = (props: Props) => null;\ntype Props = {children: string};\n";
        let found = diagnostics("web/src/component/Button/index.tsx", source);
        let problems: Vec<_> = found.iter().map(|item| item.problem.as_str()).collect();
        assert_eq!(
            problems,
            vec![
                "The props type `Props` is not an interface.",
                "The props type `Props` is not exported.",
                "The props type `Props` is after the component.",
            ]
        );
    }

    #[test]
    fn a_props_type_alias_fails() {
        let source = "export type Props = {children: string};\nexport const Button = (props: Props) => props.children;\n";
        let found = diagnostics("web/src/component/Button/index.tsx", source);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 1);
        assert_eq!(found[0].problem, "The props type `Props` is not an interface.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Declare the props type as an interface.");
    }

    #[test]
    fn a_props_type_that_is_not_a_type_name_fails() {
        let inline = "export function Button(props: {children: string}) {}\n";
        let qualified = "export function Button(props: Types.Props) {}\n";
        let union = "export function Button(props: Props | null) {}\n";
        for source in [inline, qualified, union] {
            let found = diagnostics("web/src/component/Button/index.tsx", source);
            assert_eq!(found.len(), 1, "{source}");
            assert_eq!(found[0].column, 31);
            assert_eq!(found[0].problem, "The props type does not have the name `Props`.");
            assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Name the props type `Props`, and declare it as an interface.");
        }
    }
}
