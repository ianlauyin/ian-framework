use ian_lint::ts::jsx_prop_read;

use crate::support::COMPONENT;
use crate::support::check;

#[test]
fn jsx_prop_that_is_not_read_again_after_its_condition_passes() {
    let source = r#"
interface Props {
    footer?: JSX.Element;
    title: string;
    children: JSX.Element;
}
function A(props: Props): JSX.Element {
    return <Show when={props.footer}>{footer => <div class="footer">{footer()}</div>}</Show>;
}
function B(props: Props): JSX.Element {
    return <Show when={props.title}>{props.title}</Show>;
}
function C(props: Props): JSX.Element {
    return <Show when={props.loading} fallback={props.children}>{props.children}</Show>;
}
function D(props: Props): JSX.Element {
    return <Show when={props.footer} fallback={props.footer}>{footer => footer()}</Show>;
}
function E(props: Props): JSX.Element {
    return props.footer ? null : <p>{props.footer}</p>;
}
function F(props: Props): JSX.Element {
    return props.title ? <h1>{props.title}</h1> : null;
}
function G(props: Props): JSX.Element {
    return props.loading && props.footer;
}
const local = {footer: "a"};
function H(): JSX.Element {
    return <Show when={local.footer}>{local.footer}</Show>;
}
function I(props: Props): JSX.Element {
    return (
        <div>
            <span>{props.children}</span>
            <div class="tooltip">{props.children}</div>
        </div>
    );
}
"#;
    assert!(check(COMPONENT, jsx_prop_read::diagnose, source).is_empty());
}

#[test]
fn show_that_reads_its_jsx_prop_again_fails() {
    let source = "
interface Props {
    header?: JSX.Element | null;
    slides: JSXElement[];
    children: JSX.Element;
}
export function Modal(props: Props) {
    return (
        <Switch>
            <Match when={props.header}>
                <div>{props.header}</div>
            </Match>
            <Show when={props.children}>{props.children}</Show>
            <Show when={props.slides}>{props.slides}</Show>
        </Switch>
    );
}
";
    let errors = check(COMPONENT, jsx_prop_read::diagnose, source);
    assert_eq!(errors.len(), 3);
    assert_eq!(
        errors[0],
        "11 `props.header` is read again after its condition. | Use the callback of `<Show>`: `{header => header()}`, or `{header => header}` with `keyed`."
    );
    assert!(errors[1].starts_with("13 `props.children`"));
    assert!(errors[2].starts_with("14 `props.slides`"));
}

#[test]
fn cast_split_props_ternary_or_and_that_reads_its_jsx_prop_again_fails() {
    let source = "
interface Props {
    footer?: JSX.Element;
}
function A(props: Props): JSX.Element {
    return <Show when={Boolean(props.footer)}>{props.footer}</Show>;
}
function B(props: Props): JSX.Element {
    const [own, rest] = splitProps(props, [\"footer\"]);
    return <Show when={!!own.footer}>{own.footer}</Show>;
}
function C(props: Props): JSX.Element {
    return props.footer ? <p>{props.footer}</p> : null;
}
function D(props: Props): JSX.Element {
    return props.footer && <p>{props.footer}</p>;
}
";
    let errors = check(COMPONENT, jsx_prop_read::diagnose, source);
    let lines: Vec<&str> = errors.iter().map(|error| error.split(' ').next().unwrap_or_default()).collect();
    assert_eq!(lines, ["6", "10", "13", "16"]);
}

#[test]
fn children_with_a_different_type_is_not_a_jsx_prop() {
    let source = r#"
interface Props {
    children: (value: string) => JSX.Element;
}
function A(props: Props): JSX.Element {
    return <Show when={props.children}>{props.children("a")}</Show>;
}
"#;
    assert!(check(COMPONENT, jsx_prop_read::diagnose, source).is_empty());
}

#[test]
fn prop_is_looked_up_in_the_type_of_its_props_parameter() {
    let source = "
import type {LayoutProps} from './type';
interface Column {
    title: JSX.Element;
}
interface Props {
    title: string;
}
function Head(props: Props): JSX.Element {
    return <Show when={props.title}>{props.title}</Show>;
}
function Layout(props: LayoutProps): JSX.Element {
    return <Show when={props.children}>{props.children}</Show>;
}
function Label(props: {children?: JSX.Element}): JSX.Element {
    return <Show when={props.children}>{props.children}</Show>;
}
";
    let errors = check(COMPONENT, jsx_prop_read::diagnose, source);
    assert_eq!(errors.len(), 1);
    assert!(errors[0].starts_with("16 `props.children`"));
}
