use ian_lint_framework_fe::ts::const_name;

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
    assert_eq!(check(UTIL, const_name::diagnose, source), Vec::<String>::new());
}

#[test]
fn each_value_must_be_all_upper() {
    let source = "
const minAmount = 0.01;
export const PageContext = createContext<Page>();
export const mainPage = registerPage(new MainPage());
";
    assert_eq!(
        check(UTIL, const_name::diagnose, source),
        [
            "2 `minAmount` is a top-level `const` value, but is not `ALL_UPPER`. | Rename it to `MIN_AMOUNT`, and update its uses.",
            "3 `PageContext` is a top-level `const` value, but is not `ALL_UPPER`. | Rename it to `PAGE_CONTEXT`, and update its uses.",
            "4 `mainPage` is a top-level `const` value, but is not `ALL_UPPER`. | Rename it to `MAIN_PAGE`, and update its uses.",
        ]
    );
}
