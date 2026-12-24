use ian_lint::ts::function_form;

use crate::support::COMPONENT;
use crate::support::UTIL;
use crate::support::check;

#[test]
fn correct_names_pass() {
    let source = r#"
const MIN_AMOUNT = 0.01;
function format(value: number): string {
    return value.toFixed(2);
}
function Row(item: Item): JSX.Element {
    return <tr>{item.name}</tr>;
}
function boot(): void {
    render(() => <App />, root);
}
const rows = items.map(item => item.name);
export function Footer(props: Props): JSX.Element {
    return <div id="main-footer" />;
}
export function SSC(): JSX.Element {
    return <div />;
}
export function formatAmount(value: number): string {
    return value.toFixed(2);
}
function Overlay(): JSX.Element {
    return createComponent(AccountOverlay, {loading: true});
}
function lazy(component: Component): Component {
    return () => createComponent(component, {});
}
export const useMain = mainModule.use;
export {format as formatValue} from "./format";
"#;
    assert_eq!(check(COMPONENT, function_form::diagnose, source), Vec::<String>::new());
}

#[test]
fn component_must_be_pascal_case() {
    let source = "
export function bonusModal(props: Props): JSX.Element {
    return <div />;
}
function renderRow(item: Item): JSX.Element {
    return <tr>{item.name}</tr>;
}
";
    assert_eq!(
        check(COMPONENT, function_form::diagnose, source),
        [
            "2 Component `bonusModal` is not `PascalCase`. | Rename it to `BonusModal`.",
            "5 Component `renderRow` is not `PascalCase`. | Rename it to `RenderRow`.",
        ]
    );
}

#[test]
fn decorator_must_be_pascal_case() {
    let correct = "
export function Confirm(message: string): ActionDecorator {
    return createActionDecorator(run => run());
}
";
    assert!(check("src/solid/decorator/Confirm.ts", function_form::diagnose, correct).is_empty());

    let source = "export function loading(key: string): ActionDecorator {}";
    assert_eq!(
        check("src/decorator/loading.ts", function_form::diagnose, source),
        ["1 Decorator `loading` is not `PascalCase`. | Rename it to `Loading`."]
    );
    assert_eq!(
        check("src/util/loading.ts", function_form::diagnose, "export function Loading(key: string): ActionDecorator {}"),
        ["1 Function `Loading` is not `camelCase`. | Rename it to `loading`."]
    );
}

#[test]
fn other_function_must_be_camel_case() {
    let source = "
export function FormatAmount(value: number): string {
    return value.toFixed(2);
}
function Parse(text: string): number {
    return Number(text);
}
export function format_amount(value: number): number {
    return value;
}
";
    assert_eq!(
        check(COMPONENT, function_form::diagnose, source),
        [
            "2 Function `FormatAmount` is not `camelCase`. | Rename it to `formatAmount`.",
            "5 Function `Parse` is not `camelCase`. | Rename it to `parse`.",
            "8 Function `format_amount` is not `camelCase`. | Rename it to `formatAmount`.",
        ]
    );
}

#[test]
fn top_level_function_in_a_const_fails() {
    let source = "
export const formatAmount = (value: number) => value.toFixed(2);
const parse = (text: string) => Number(text);
const Footer: Component<Props> = props => <div />;
const header = function (props: Props) { return null; };
";
    assert_eq!(
        check(COMPONENT, function_form::diagnose, source),
        [
            "2 `formatAmount` is a `const` function. | Write `function formatAmount() {}`.",
            "3 `parse` is a `const` function. | Write `function parse() {}`.",
            "4 `Footer` is a `const` function. | Write `function Footer() {}`.",
            "5 `header` is a `const` function. | Write `function header() {}`.",
        ]
    );
}

#[test]
fn function_that_returns_the_alias_jsx_element_is_a_component() {
    let source = "
function renderRow(props: Props): JSXElement {
    return <tr>{props.name}</tr>;
}
";
    assert_eq!(
        check(COMPONENT, function_form::diagnose, source),
        ["2 Component `renderRow` is not `PascalCase`. | Rename it to `RenderRow`."]
    );
}

#[test]
fn function_in_a_tsx_file_with_no_return_type_has_no_case_check() {
    let source = "
export function Footer(props: Props) {
    return null;
}
";
    assert!(check(COMPONENT, function_form::diagnose, source).is_empty());
    assert_eq!(check(UTIL, function_form::diagnose, source), ["2 Function `Footer` is not `camelCase`. | Rename it to `footer`."]);
}

#[test]
fn ignore_comment_is_obeyed() {
    let source = "// ian-lint-ignore --rule function-form: the library reads this name\nexport function Format_Value() {}";
    assert!(check(COMPONENT, function_form::diagnose, source).is_empty());
}

#[test]
fn initial_state_can_be_a_const_function() {
    assert!(check(UTIL, function_form::diagnose, "const initialState = () => ({});\nconst initialStore = () => ({});").is_empty());
    assert_eq!(check(UTIL, function_form::diagnose, "const otherState = () => ({});").len(), 1);
}
