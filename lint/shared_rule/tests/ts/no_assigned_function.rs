use ian_lint_shared_rule::ts::no_assigned_function;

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
    assert_eq!(check(COMPONENT, no_assigned_function::diagnose, source), Vec::<String>::new());
}

#[test]
fn top_level_function_in_a_const_fails() {
    let source = "
export const formatAmount = (value: number) => value.toFixed(2);
const parse = (text: string) => Number(text);
const Footer: Component<Props> = props => <div />;
const header = function (props: Props) { return null; };
const cast = ((text: string) => text) as Parser;
const checked = (() => 1) satisfies Counter;
";
    assert_eq!(
        check(COMPONENT, no_assigned_function::diagnose, source),
        [
            "2 `formatAmount` is a top-level `const` with a function as its value. | Write it as a function declaration: `function formatAmount(...) {...}`.",
            "3 `parse` is a top-level `const` with a function as its value. | Write it as a function declaration: `function parse(...) {...}`.",
            "4 `Footer` is a top-level `const` with a function as its value. | Write it as a function declaration: `function Footer(...) {...}`.",
            "5 `header` is a top-level `const` with a function as its value. | Write it as a function declaration: `function header(...) {...}`.",
            "6 `cast` is a top-level `const` with a function as its value. | Write it as a function declaration: `function cast(...) {...}`.",
            "7 `checked` is a top-level `const` with a function as its value. | Write it as a function declaration: `function checked(...) {...}`.",
        ]
    );
}

#[test]
fn ignore_comment_is_obeyed() {
    let source = "// ian-lint-ignore --rule no-assigned-function: the library reads this name\nexport const formatValue = () => 1;";
    assert!(check(COMPONENT, no_assigned_function::diagnose, source).is_empty());
}

#[test]
fn class_method_and_property_that_is_not_an_arrow_function_pass() {
    let source = "
class A extends PageContext<State> {
    load() {}
    count = 1;
    helper = function () {};
}
";
    assert_eq!(check(UTIL, no_assigned_function::diagnose, source), Vec::<String>::new());
}

#[test]
fn arrow_function_property_of_each_class_fails() {
    let source = "
export class A extends PageContext<State> {
    load = () => {};
    #save = () => {};
}
export abstract class B extends Module<State> {
    run = async () => {};
}
class C {
    static open = () => {};
}
const D = class extends Other {
    close = (() => {});
};
";
    assert_eq!(
        check(UTIL, no_assigned_function::diagnose, source),
        [
            "3 `load` is a class property with an arrow function as its value. | Write it as a class method.",
            "4 `#save` is a class property with an arrow function as its value. | Write it as a class method.",
            "7 `run` is a class property with an arrow function as its value. | Write it as a class method.",
            "10 `open` is a class property with an arrow function as its value. | Write it as a class method.",
            "13 `close` is a class property with an arrow function as its value. | Write it as a class method.",
        ]
    );
}

#[test]
fn a_file_outside_src_is_not_checked() {
    assert!(check("test/a.test.ts", no_assigned_function::diagnose, "class A { run = () => {}; }").is_empty());
}
