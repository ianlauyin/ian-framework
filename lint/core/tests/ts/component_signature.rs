use ian_lint_core::lint::shared_rules::ts::component_signature;

use crate::support::COMPONENT;
use crate::support::UTIL;
use crate::support::check;

#[test]
fn file_that_is_not_in_src_passes() {
    let source = "export function Loader(props: object): JSX.Element {}";
    assert!(check("test/module/main.test.tsx", component_signature::diagnose, source).is_empty());
}

#[test]
fn file_that_is_not_tsx_passes() {
    let source = "
export function Loader(props: object): JSX.Element {}
function format(value: number) {}
";
    assert!(check(UTIL, component_signature::diagnose, source).is_empty());
}

#[test]
fn function_with_no_return_type_fails() {
    let source = "
export function Footer(props: Props) {
    const content = <div />;
    return content;
}
function format(value: number) {
    return value.toFixed(2);
}
";
    assert_eq!(
        check(COMPONENT, component_signature::diagnose, source),
        [
            "2 `Footer` has no return type. | Add it. A component returns `JSX.Element`.",
            "6 `format` has no return type. | Add it. A component returns `JSX.Element`.",
        ]
    );
}

#[test]
fn component_that_returns_the_alias_jsx_element_fails() {
    let source = "
export function Footer(props: Props): JSXElement {
    return <div />;
}
";
    assert_eq!(check(COMPONENT, component_signature::diagnose, source), ["2 `Footer` returns `JSXElement`. | Write `JSX.Element`."]);
}

#[test]
fn component_with_a_parameter_that_is_not_props_fails() {
    let source = "
function Row(item: Item): JSX.Element {}
export function Cell({row}: CellProps): JSX.Element {}
function format(value: number): string {}
export function alert(title: string, body: JSX.Element): Promise<boolean> {}
";
    let problem = "The parameter of the component does not have the name `props`. | Rename it to `props`, and read each prop as `props.name`.";
    assert_eq!(check(COMPONENT, component_signature::diagnose, source), [format!("2 {problem}"), format!("3 {problem}")]);
}
