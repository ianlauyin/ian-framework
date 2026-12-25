use std::ffi::OsStr;
use std::path::Path;

use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::Expression;
use oxc_ast::ast::FormalParameter;
use oxc_ast::ast::Statement;
use oxc_ast::ast::TSType;
use oxc_span::GetSpan as _;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::case::Case;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "component-folder",
    reason: Some(
        "The path gives the component name, and each component has the same name for its props type. An exported props type before the component lets a caller read the props first and import them.",
    ),
};

const PROPS: &str = "Props";
/// The folder of the outermost component of a page. The outermost component of the root page has this name.
const MAIN: &str = "Main";

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let parts: Vec<_> = path.iter().filter_map(OsStr::to_str).collect();
    let Some((component_name, export_fix, checks_props)) = component_name(&parts) else {
        return Vec::new();
    };
    let mut diagnostics = Vec::new();
    let component = file.declarations().find_map(|(exported, declaration)| component(declaration, &component_name).filter(|_| exported));
    let Some((component_start, parameter)) = component else {
        diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, format!("The file has no named export `{component_name}`."), export_fix));
        return diagnostics;
    };
    let Some(annotation) = parameter.and_then(|parameter| parameter.type_annotation.as_ref()).filter(|_| checks_props) else {
        return diagnostics;
    };
    let props = &annotation.type_annotation;
    let type_name = if let TSType::TSTypeReference(reference) = props {
        Some(file.text(&reference.type_name))
    } else {
        None
    };
    if type_name == Some(PROPS) {
        check_props(&mut diagnostics, path, file, component_start);
        return diagnostics;
    }
    let (problem, fix) = if let Some(name) = type_name.filter(|name| !name.contains('.')) {
        (format!("The props type `{name}` does not have the name `{PROPS}`."), format!("Name the props type `{PROPS}`."))
    } else {
        (
            format!("The props type does not have the name `{PROPS}`."),
            format!("Name the props type `{PROPS}`, and declare it as an interface."),
        )
    };
    let (line, column) = file.position(props.span().start);
    diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    diagnostics
}

/// The name of the component of a file, the fix for a file with no export of that name, and if the props type is
/// checked. The props type of a component of a page is not checked.
///
/// The name of an `index.tsx` is the name of its folder, and the name of a different file is the name of the file. In
/// `component`, a file with a name that starts with a lowercase letter is not a component. In `page`, the name of the `index.tsx` of a page or of its `Main` folder is the name of the page.
fn component_name(parts: &[&str]) -> Option<(String, &'static str, bool)> {
    const BY_FOLDER: &str = "Export the component with the name of its folder.";
    const BY_FILE: &str = "Export the component with the name of its file.";
    match parts {
        ["src", "component", .., folder, "index.tsx"] => Some(((*folder).to_owned(), BY_FOLDER, true)),
        ["src", "component", .., file] => {
            let name = file.strip_suffix(".tsx").filter(|name| name.starts_with(|first: char| first.is_ascii_uppercase()))?;
            Some((name.to_owned(), BY_FILE, true))
        }
        ["src", "page", folders @ .., file] => {
            let name = file.strip_suffix(".tsx")?;
            if name != "index" {
                return Some((name.to_owned(), BY_FILE, false));
            }
            let is_page = |folder: &&str| folder.starts_with(|first: char| first.is_ascii_lowercase());
            if let Some(folder) = folders.last().filter(|folder| **folder != MAIN && !is_page(folder)) {
                return Some(((*folder).to_owned(), BY_FOLDER, false));
            }
            let page = folders.iter().take_while(|folder| is_page(folder)).last();
            let page_name = page.map_or_else(|| MAIN.to_owned(), |page| Case::Pascal.convert(page));
            Some((page_name, "Export the component with the name of its page.", false))
        }
        _ => None,
    }
}

/// The start and the first parameter of the component `name`, when the declaration declares it. A component is a
/// function declaration, or a variable with a function as its value.
fn component<'a>(declaration: &'a Declaration<'static>, name: &str) -> Option<(u32, Option<&'a FormalParameter<'static>>)> {
    if let Declaration::FunctionDeclaration(function) = declaration {
        let has_name = function.id.as_ref().is_some_and(|id| id.name == name);
        has_name.then(|| (function.span.start, function.params.items.first()))
    } else if let Declaration::VariableDeclaration(variables) = declaration {
        let declarator = variables
            .declarations
            .iter()
            .find(|declarator| matches!(&declarator.id, BindingPattern::BindingIdentifier(id) if id.name == name))?;
        let params = if let Some(Expression::ArrowFunctionExpression(arrow)) = &declarator.init {
            Some(&arrow.params)
        } else if let Some(Expression::FunctionExpression(function)) = &declarator.init {
            Some(&function.params)
        } else {
            None
        };
        Some((variables.span.start, params.and_then(|params| params.items.first())))
    } else {
        None
    }
}

fn check_props(diagnostics: &mut Vec<Diagnostic>, path: &Path, file: &TsFile, component_start: u32) {
    let props = file.semantic.nodes().program().body.iter().find_map(|statement| {
        let (exported, declaration) = if let Statement::ExportDeclaration(export) = statement {
            (true, &export.declaration)
        } else {
            (false, statement.as_declaration()?)
        };
        let (name, is_interface) = if let Declaration::TSInterfaceDeclaration(interface) = declaration {
            (interface.id.name, true)
        } else if let Declaration::TSTypeAliasDeclaration(alias) = declaration {
            (alias.id.name, false)
        } else {
            return None;
        };
        // The position of an exported type is the position of its `export`.
        (name == PROPS).then_some((statement.span().start, exported, is_interface))
    });
    let Some((start, exported, is_interface)) = props else { return };
    let (line, column) = file.position(start);
    if !is_interface {
        let problem = format!("The props type `{PROPS}` is not an interface.");
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, "Declare the props type as an interface."));
    }
    if !exported {
        let problem = format!("The props type `{PROPS}` is not exported.");
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, "Export the props type."));
    }
    if start > component_start {
        let problem = format!("The props type `{PROPS}` is after the component.");
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, "Declare the props type before the component."));
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use ian_lint_core::diagnostic::Diagnostic;

    use super::diagnose;

    use crate::ts::tests::with_source;

    fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
        with_source(Path::new(path), source, diagnose)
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
            assert!(diagnostics("src/component/Button/index.tsx", source).is_empty());
        }
        assert!(diagnostics("src/component/Dialog/Button/index.tsx", function).is_empty());
    }

    #[test]
    fn a_file_that_is_not_the_index_of_a_component_passes() {
        let source = "export function Other(props: OtherProps) {}\n";
        for path in ["src/component/Button/part.tsx", "src/module/login/Main/index.tsx", "src/page/login/context.ts"] {
            assert!(diagnostics(path, source).is_empty());
        }
    }

    #[test]
    fn a_component_of_a_page_has_the_name_of_its_file_its_folder_or_its_page() {
        let cases = [
            ("src/page/login/Main/BackButton.tsx", "BackButton"),
            ("src/page/login/Main/Form/index.tsx", "Form"),
            ("src/page/login/Main/index.tsx", "Login"),
            ("src/page/user-layout/client-detail/Main/index.tsx", "ClientDetail"),
            ("src/page/user-layout/home/index.tsx", "Home"),
            ("src/page/Main/index.tsx", "Main"),
            ("src/page/Main/Toast/index.tsx", "Toast"),
        ];
        for (path, name) in cases {
            assert!(diagnostics(path, &format!("export function {name}(): JSX.Element {{}}\n")).is_empty(), "{path}");
            let found = diagnostics(path, "export function Other(): JSX.Element {}\n");
            assert_eq!(found.len(), 1, "{path}");
            assert_eq!(found[0].problem, format!("The file has no named export `{name}`."));
        }
        let found = diagnostics("src/page/login/Main/index.tsx", "export function Main() {}\n");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Export the component with the name of its page.");
        assert!(diagnostics("src/page/login/Main/BackButton.tsx", "export function BackButton(props: {id: string}) {}\n").is_empty());
        let by_file = diagnostics("src/page/login/Main/BackButton.tsx", "export function Main() {}\n");
        assert_eq!(by_file[0].fix.as_deref().unwrap_or_default(), "Export the component with the name of its file.");
    }

    #[test]
    fn a_component_with_a_different_name_fails() {
        let source = "export function Other() {}\nfunction Button() {}\n";
        let found = diagnostics("src/component/Button/index.tsx", source);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 1);
        assert_eq!(found[0].rule.id, "component-folder");
        assert_eq!(found[0].problem, "The file has no named export `Button`.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Export the component with the name of its folder.");
    }

    #[test]
    fn a_component_with_no_folder_has_the_name_of_its_file() {
        for path in ["src/component/Button.tsx", "src/component/Dialog/Button.tsx"] {
            assert!(diagnostics(path, "export interface Props {}\nexport function Button(props: Props) {}\n").is_empty());
            let by_file = diagnostics(path, "export function Other() {}\n");
            assert_eq!(by_file.len(), 1);
            assert_eq!(by_file[0].fix.as_deref().unwrap_or_default(), "Export the component with the name of its file.");
            assert_eq!(diagnostics(path, "export function Button(props: ButtonProps) {}\n").len(), 1);
        }
    }

    #[test]
    fn a_props_type_with_a_different_name_fails() {
        let source = "export function Button(props: ButtonProps) {}\n";
        let found = diagnostics("src/component/Button/index.tsx", source);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].column, 31);
        assert_eq!(found[0].problem, "The props type `ButtonProps` does not have the name `Props`.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Name the props type `Props`.");
    }

    #[test]
    fn a_props_type_that_is_not_exported_fails() {
        let source = "interface Props {\n    children: string;\n}\n\nexport function Button(props: Props) {}\n";
        let found = diagnostics("src/component/Button/index.tsx", source);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 1);
        assert_eq!(found[0].rule.id, "component-folder");
        assert_eq!(found[0].problem, "The props type `Props` is not exported.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Export the props type.");
    }

    #[test]
    fn a_props_type_after_the_component_fails() {
        let source = "export function Button(props: Props) {}\n\nexport interface Props {\n    children: string;\n}\n";
        let found = diagnostics("src/component/Button/index.tsx", source);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 3);
        assert_eq!(found[0].problem, "The props type `Props` is after the component.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Declare the props type before the component.");
    }

    #[test]
    fn a_private_props_alias_after_the_component_gives_three_errors() {
        let source = "export const Button = (props: Props) => null;\ntype Props = {children: string};\n";
        let found = diagnostics("src/component/Button/index.tsx", source);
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
        let found = diagnostics("src/component/Button/index.tsx", source);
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
            let found = diagnostics("src/component/Button/index.tsx", source);
            assert_eq!(found.len(), 1, "{source}");
            assert_eq!(found[0].column, 31);
            assert_eq!(found[0].problem, "The props type does not have the name `Props`.");
            assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Name the props type `Props`, and declare it as an interface.");
        }
    }

    #[test]
    fn the_error_of_an_exported_props_type_is_at_its_export_and_a_file_outside_src_is_not_checked() {
        let source = "export function Button(props: Props) {}\n\n  export type Props = {children: string};\n";
        let found = diagnostics("src/component/Button/index.tsx", source);
        let errors: Vec<_> = found.iter().map(|item| (item.line, item.column, item.problem.as_str())).collect();
        assert_eq!(
            errors,
            [(3, 3, "The props type `Props` is not an interface."), (3, 3, "The props type `Props` is after the component.")]
        );
        assert!(diagnostics("component/Button/index.tsx", source).is_empty());
    }
}
