use ian_lint_core::lint::shared_rules::ts::single_method_class;

use crate::support::UTIL;
use crate::support::check;

#[test]
fn function_group_with_one_public_method_fails() {
    let source = "
export class ChatGPTPickUtil {
    static compute(input: Input) {}

    private static parse(text: string) {}

    static #trim(text: string) {}
}";
    let errors = check(UTIL, single_method_class::diagnose, source);
    assert_eq!(
        errors,
        ["2 The class `ChatGPTPickUtil` has only one public method, `compute`. | Change it to `export function computeChatGPTPick()`, and delete the class."]
    );

    let with_private_field = "export class ShortcutUtil {\n    private static readonly KEY = \"k\";\n\n    static bind() {}\n}";
    assert_eq!(check(UTIL, single_method_class::diagnose, with_private_field).len(), 1);

    let strategy = "export class SSC {\n    static cells(order: Order) {}\n\n    private static digits(order: Order) {}\n}";
    assert_eq!(
        check(UTIL, single_method_class::diagnose, strategy),
        ["1 The class `SSC` has only one public method, `cells`. | Change it to `export function cellsSSC()`, and delete the class."]
    );
}

#[test]
fn other_classes_pass() {
    let group = "export class BonusUtil {\n    static validate(plan: Plan) {}\n\n    static transform(plan: Plan) {}\n}";
    assert!(check(UTIL, single_method_class::diagnose, group).is_empty());

    let instance = "export class Timer {\n    private id = 0;\n\n    start() {}\n}";
    assert!(check(UTIL, single_method_class::diagnose, instance).is_empty());

    let constants = "export class LimitUtil {\n    static readonly MAX = 10;\n}";
    assert!(check(UTIL, single_method_class::diagnose, constants).is_empty());

    let with_public_field = "export class DLTStrategyManager {\n    static readonly LIST = DLTStrategyManager.createList();\n\n    static dltText() {}\n\n    private static createList() {}\n}";
    assert!(check(UTIL, single_method_class::diagnose, with_public_field).is_empty());

    let local = "class LocalUtil {\n    static run() {}\n}";
    assert!(check(UTIL, single_method_class::diagnose, local).is_empty());
}
