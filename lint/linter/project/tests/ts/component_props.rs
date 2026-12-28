use std::path::Path;

use ian_lint::rule::ts::component_props::diagnose;
use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;

fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
    let path = Path::new(path);
    diagnose(path, &TsFile::parse(path, source).unwrap())
}

#[test]
fn a_component_with_the_props_type_passes() {
    let function = "\
export interface Props {
    children: string;
}

export function Button(props: Props): JSX.Element {
    return props.children;
}
";
    let one_line = "export interface Props {\n    children: string;\n}\n\nexport function Button(props: Props): JSX.Element {}\n";
    let generic = "export interface Props<T> {}\nexport function Button(props: Props<string>): JSX.Element {}\n";
    let none = "export function Button(): JSX.Element {}\n";
    for source in [function, one_line, generic, none] {
        assert!(diagnostics("src/component/Button/index.tsx", source).is_empty());
    }
    assert!(diagnostics("src/component/Dialog/Button/index.tsx", function).is_empty());
}

#[test]
fn a_file_that_is_not_in_component_passes() {
    let source = "export function Form(props: FormProps): JSX.Element {}\n";
    for path in ["src/module/login/Main/index.tsx", "src/page/login/Main/Form.tsx", "component/Form/index.tsx"] {
        assert!(diagnostics(path, source).is_empty());
    }
}

#[test]
fn a_function_that_is_not_an_exported_component_passes() {
    let other = "export function columns(name: string): string[] {}\n";
    let private = "function Row(props: RowProps): JSX.Element {}\n";
    let no_type = "export function Button(props): JSX.Element {}\n";
    // `component-signature` and `no-assigned-function` report these two.
    let no_return_type = "export function Button(props: ButtonProps) {}\n";
    let constant = "export const Button = (props: ButtonProps): JSX.Element => null;\n";
    for source in [other, private, no_type, no_return_type, constant] {
        assert!(diagnostics("src/component/Button/index.tsx", source).is_empty(), "{source}");
    }
}

#[test]
fn each_exported_component_of_a_file_is_checked() {
    let source = "\
export function Button(props: ButtonProps): JSX.Element {}
export function Link(props: LinkProps): JSX.Element {}
";
    let found = diagnostics("src/component/Button/parts.tsx", source);
    assert_eq!(found.iter().map(|item| item.line).collect::<Vec<_>>(), [1, 2]);
}

#[test]
fn a_props_type_of_two_components_is_reported_one_time() {
    let source = "\
export function Button(props: Props): JSX.Element {}
export interface Props {}
export function Link(props: Props): JSX.Element {}
";
    let found = diagnostics("src/component/Button/index.tsx", source);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 2);
    assert_eq!(found[0].problem, "The props type `Props` is after the component.");
}

#[test]
fn a_component_with_no_folder_is_checked() {
    for path in ["src/component/Button.tsx", "src/component/Dialog/Button.tsx"] {
        assert!(diagnostics(path, "export interface Props {}\nexport function Button(props: Props): JSX.Element {}\n").is_empty());
        assert_eq!(diagnostics(path, "export function Button(props: ButtonProps): JSX.Element {}\n").len(), 1);
    }
}

#[test]
fn a_props_type_with_a_different_name_fails() {
    let source = "export function Button(props: ButtonProps): JSX.Element {}\n";
    let found = diagnostics("src/component/Button/index.tsx", source);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].column, 31);
    assert_eq!(found[0].problem, "The props type `ButtonProps` does not have the name `Props`.");
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Name the props type `Props`.");
}

#[test]
fn a_props_type_that_the_file_does_not_declare_fails() {
    let imported = "import type {Props} from \"./type\";\nexport function Button(props: Props): JSX.Element {}\n";
    let missing = "\nexport function Button(props: Props): JSX.Element {}\n";
    for source in [imported, missing] {
        let found = diagnostics("src/component/Button/index.tsx", source);
        assert_eq!(found.len(), 1, "{source}");
        assert_eq!((found[0].line, found[0].column), (2, 31));
        assert_eq!(found[0].problem, "The file does not declare the props type `Props`.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Declare `export interface Props` in this file, before the component.");
    }
}

#[test]
fn a_props_type_that_is_not_exported_fails() {
    let source = "interface Props {\n    children: string;\n}\n\nexport function Button(props: Props): JSX.Element {}\n";
    let found = diagnostics("src/component/Button/index.tsx", source);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 1);
    assert_eq!(found[0].rule.id, "component-props");
    assert_eq!(found[0].problem, "The props type `Props` is not exported.");
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Export the props type.");
}

#[test]
fn a_props_type_after_the_component_fails() {
    let source = "export function Button(props: Props): JSX.Element {}\n\nexport interface Props {\n    children: string;\n}\n";
    let found = diagnostics("src/component/Button/index.tsx", source);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 3);
    assert_eq!(found[0].problem, "The props type `Props` is after the component.");
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Declare the props type before the component.");
}

#[test]
fn a_private_props_alias_after_the_component_gives_three_errors() {
    let source = "export function Button(props: Props): JSX.Element {}\ntype Props = {children: string};\n";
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
    let source = "export type Props = {children: string};\nexport function Button(props: Props): JSX.Element {}\n";
    let found = diagnostics("src/component/Button/index.tsx", source);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 1);
    assert_eq!(found[0].problem, "The props type `Props` is not an interface.");
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Declare the props type as an interface.");
}

#[test]
fn a_props_type_that_is_not_a_type_name_fails() {
    let inline = "export function Button(props: {children: string}): JSX.Element {}\n";
    let qualified = "export function Button(props: Types.Props): JSX.Element {}\n";
    let union = "export function Button(props: Props | null): JSX.Element {}\n";
    for source in [inline, qualified, union] {
        let found = diagnostics("src/component/Button/index.tsx", source);
        assert_eq!(found.len(), 1, "{source}");
        assert_eq!(found[0].column, 31);
        assert_eq!(found[0].problem, "The props type does not have the name `Props`.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Name the props type `Props`, and declare it as an interface.");
    }
}

#[test]
fn the_error_of_an_exported_props_type_is_at_its_export() {
    let source = "export function Button(props: Props): JSX.Element {}\n\n  export type Props = {children: string};\n";
    let found = diagnostics("src/component/Button/index.tsx", source);
    let errors: Vec<_> = found.iter().map(|item| (item.line, item.column, item.problem.as_str())).collect();
    assert_eq!(
        errors,
        [(3, 3, "The props type `Props` is not an interface."), (3, 3, "The props type `Props` is after the component.")]
    );
}
