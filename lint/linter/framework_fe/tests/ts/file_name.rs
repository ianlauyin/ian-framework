use ian_lint_framework_fe::rule::ts::file_name;

use crate::support::check;

fn errors(path: &str, source: &str) -> Vec<String> {
    check(path, file_name::diagnose, source)
}

#[test]
fn correct_names_pass() {
    assert!(errors("src/bonus/BonusUtil.ts", "export class BonusUtil {}\nexport type Plan = {};").is_empty());
    assert!(errors("src/bonus/bonusCatalogName.ts", "export function bonusCatalogName() {}").is_empty());
    assert!(errors("src/component/BonusModal.tsx", "export function BonusModal(props: Props): JSX.Element {\n    return <div />;\n}").is_empty());
    assert!(
        errors(
            "src/util/parse.ts",
            "export function parse(text: string): number;\nexport function parse(text: number): number;\nexport function parse(text: unknown) {}"
        )
        .is_empty()
    );
    assert!(errors("src/game/game-data.ts", "export const GAME_DATA = {};").is_empty());
    assert!(errors("src/order/order-status.ts", "export function prizeColumn() {}\nexport function statusName() {}").is_empty());
    assert!(errors("src/bonus/bonus-type.ts", "export type BonusPlan = {};\nexport interface Rate {}").is_empty());
    assert!(errors("src/util/pk10.ts", "export const A = 1;\nexport const B = 2;").is_empty());
    assert!(errors("src/main.ts", "const local = 1;\nsetup(local);").is_empty());
}

#[test]
fn name_of_one_class_or_function_fails() {
    assert_eq!(
        errors("src/bonus/bonus-util.ts", "export class BonusUtil {}"),
        ["1 The file exports only `BonusUtil`, but the file name is `bonus-util`. | Rename the file to `BonusUtil`, and update the imports."]
    );
    assert_eq!(
        errors("src/util/string.ts", "export function kebabCase() {}\nexport type Case = string;"),
        ["1 The file exports only `kebabCase`, but the file name is `string`. | Rename the file to `kebabCase`, and update the imports."]
    );
    assert_eq!(errors("src/component/modal.tsx", "export default function BonusModal() {}").len(), 1);
}

#[test]
fn kebab_case_fails() {
    assert_eq!(
        errors("src/util/Logger.ts", "export const LOGGER = {};"),
        ["1 The file name `Logger` is not `kebab-case`, and the file does not export only one class, function or component. | Rename the file to `logger`, and update the imports."]
    );
    assert_eq!(
        errors("src/game/AutobetUtil.ts", "export class AutobetUtil {}\nexport const AutobetGeneratorMode = {};"),
        ["1 The file name `AutobetUtil` is not `kebab-case`, and the file does not export only one class, function or component. | Rename the file to `autobet-util`, and update the imports."]
    );
    assert_eq!(
        errors("src/bonus/BonusPlan.ts", "export type BonusPlan = {};"),
        ["1 The file name `BonusPlan` is not `kebab-case`, and the file does not export only one class, function or component. | Rename the file to `bonus-plan`, and update the imports."]
    );
    assert_eq!(errors("src/game/ChatGPTPick.ts", "export * from \"./pick\";").len(), 1);
    assert!(errors("src/game/ChatGPTPick.ts", "export * from \"./pick\";")[0].contains("`chat-gpt-pick`"));
}

#[test]
fn file_with_no_declared_export_is_kebab_case() {
    assert_eq!(errors("src/util/SetupPage.ts", "setup();").len(), 1);
    assert_eq!(errors("src/util/Plan.ts", "const Plan = {};\nexport {Plan};").len(), 1);
    assert_eq!(errors("src/util/Plan.ts", "export default {};").len(), 1);
    assert!(errors("src/vite-env.d.ts", "declare const VERSION: string;").is_empty());
}

#[test]
fn index_file_has_no_exception() {
    assert!(errors("src/index.ts", "export {A} from \"./a\";\nexport {B} from \"./b\";").is_empty());
    assert_eq!(
        errors("src/component/Footer/index.tsx", "export function Footer(): JSX.Element {\n    return <div />;\n}"),
        ["1 The file exports only `Footer`, but the file name is `index`. | Rename the file to `Footer`, and update the imports."]
    );
}

#[test]
fn name_of_one_component_with_different_exports() {
    let toast = "export class ToastUtil {}\nexport function Toast(): JSX.Element {\n    return <div />;\n}";
    assert!(errors("src/component/Toast.tsx", toast).is_empty());
    assert_eq!(
        errors("src/component/toast-item.tsx", toast),
        ["1 The file exports only one component, `Toast`, but the file name is `toast-item`. | Rename the file to `Toast`, and update the imports."]
    );
}

#[test]
fn more_than_one_component_is_kebab_case() {
    let frame = "export function Frame(): JSX.Element {\n    return <div />;\n}\nexport function Row(): JSX.Element {\n    return <div />;\n}";
    assert!(errors("src/component/frame-part.tsx", frame).is_empty());
    assert_eq!(errors("src/component/Frame.tsx", frame).len(), 1);
}

#[test]
fn return_type_tells_a_component_from_a_different_function() {
    assert_eq!(errors("src/component/Toast.tsx", "export class ToastUtil {}\nexport function Toast() {}").len(), 1);
    let toast = "export function Toast(): JSX.Element {}\nexport function Decorator(): void {}";
    assert!(errors("src/component/Toast.tsx", toast).is_empty());
}
