use ian_lint_core::lint::shared_rules::ts::function_in_object;

use crate::support::COMPONENT;
use crate::support::check;

#[test]
fn object_without_a_function_passes() {
    let source = "
export const NESTED = {
    handlers: {open() {}},
    ...OTHER,
};
export const EMPTY = {};
export const GAME_TAGS = {SSC: \"hot\"} as const;
const format = (value: number) => value.toFixed(2);
let handlers = {
    open() {},
};
";
    assert_eq!(check(COMPONENT, function_in_object::diagnose, source), Vec::<String>::new());
}

#[test]
fn object_with_a_function_fails() {
    let source = "
export const FormatUtil = {
    formatAmount(value: number) {},
};
export const ASSERTION: {check(data: Data): asserts data is Item} = {
    check(data: Data): asserts data is Item {},
};
export const TOAST = {
    success: (text: string): void => show(text),
    error: function (text: string): void {},
};
const HANDLERS = {
    open() {},
} satisfies Handlers;
export const MIXED = {
    limit: 1,
    format() {},
};
";
    assert_eq!(
        check(COMPONENT, function_in_object::diagnose, source),
        [
            "2 `FormatUtil` is an object with a function. | Write `class FormatUtil` with `static` members.",
            "5 `ASSERTION` is an object with a function. | Write `class ASSERTION` with `static` members.",
            "8 `TOAST` is an object with a function. | Write `class TOAST` with `static` members.",
            "12 `HANDLERS` is an object with a function. | Write `class HANDLERS` with `static` members.",
            "15 `MIXED` is an object with a function. | Write `class MIXED` with `static` members.",
        ]
    );
}

#[test]
fn ignore_comment_is_obeyed() {
    let source = "// ian-lint-ignore --rule function-in-object: a library reads this object\nexport const HOOKS = {\n    open() {},\n};";
    assert!(check(COMPONENT, function_in_object::diagnose, source).is_empty());
}
