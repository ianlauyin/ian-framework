use ian_lint_framework_fe::rule::ts::top_level_name_case;

use crate::support::COMPONENT;
use crate::support::UTIL;
use crate::support::check;

#[test]
fn correct_names_pass() {
    let source = "
const MASK = \"***\";
export const MODULES: Partial<ModuleMap> = {};
const format = (value: number) => value.toFixed(2);
let counter = 0;
export function load() {
    const localValue = 1;
    return localValue;
}
";
    assert_eq!(check(UTIL, top_level_name_case::diagnose, source), Vec::<String>::new());
}

#[test]
fn each_value_must_be_all_upper() {
    let source = "
const minAmount = 0.01;
export const PageContext = createContext<Page>();
export const mainPage = registerPage(new MainPage());
";
    assert_eq!(
        check(UTIL, top_level_name_case::diagnose, source),
        [
            "2 The constant `minAmount` is not `ALL_UPPER`. | Rename it to `MIN_AMOUNT`, and update its uses.",
            "3 The constant `PageContext` is not `ALL_UPPER`. | Rename it to `PAGE_CONTEXT`, and update its uses.",
            "4 The constant `mainPage` is not `ALL_UPPER`. | Rename it to `MAIN_PAGE`, and update its uses.",
        ]
    );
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
        check(COMPONENT, top_level_name_case::diagnose, source),
        [
            "2 The component `bonusModal` is not `PascalCase`. | Rename it to `BonusModal`, and update its uses.",
            "5 The component `renderRow` is not `PascalCase`. | Rename it to `RenderRow`, and update its uses.",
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
    assert!(check("src/solid/decorator/Confirm.ts", top_level_name_case::diagnose, correct).is_empty());

    let source = "export function loading(key: string): ActionDecorator {}";
    assert_eq!(
        check("src/decorator/loading.ts", top_level_name_case::diagnose, source),
        ["1 The decorator `loading` is not `PascalCase`. | Rename it to `Loading`, and update its uses."]
    );
    assert_eq!(
        check("src/util/loading.ts", top_level_name_case::diagnose, "export function Loading(key: string): ActionDecorator {}"),
        ["1 The function `Loading` is not `camelCase`. | Rename it to `loading`, and update its uses."]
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
        check(COMPONENT, top_level_name_case::diagnose, source),
        [
            "2 The function `FormatAmount` is not `camelCase`. | Rename it to `formatAmount`, and update its uses.",
            "5 The function `Parse` is not `camelCase`. | Rename it to `parse`, and update its uses.",
            "8 The function `format_amount` is not `camelCase`. | Rename it to `formatAmount`, and update its uses.",
        ]
    );
}
