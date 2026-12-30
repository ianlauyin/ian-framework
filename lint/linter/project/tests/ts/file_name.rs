use ian_lint::rule::ts::file_name;

use crate::support::check;

#[test]
fn ajax_file_is_not_checked() {
    for path in ["src/util/ajax/shared_type.ts", "src/util/ajax/api/client-group.ts", "src/util/ajax/shared-type/clientView.ts"] {
        assert!(check(path, file_name::diagnose, "export function other(): void {}").is_empty(), "{path}");
    }
}

#[test]
fn index_file_is_not_checked() {
    let paths = [
        "src/index.tsx",
        "src/module/client-detail/index.ts",
        "src/i18n/zh-Hans/index.ts",
        "src/util/game-logo/index.ts",
        "src/component/Button/index.tsx",
        "src/page/login/Main/index.tsx",
    ];
    for path in paths {
        assert!(errors(path, "export function Other(): JSX.Element {}").is_empty(), "{path}");
    }
}

#[test]
fn component_has_the_name_of_its_file() {
    // The folder of the file has no effect.
    for path in ["src/page/login/Main/Button.tsx", "src/component/Dialog/Button.tsx", "src/util/Button.tsx"] {
        assert!(errors(path, "export function Button(): JSX.Element {}").is_empty(), "{path}");
        assert_eq!(
            errors(path, "export function Other(): JSX.Element {}\nfunction Button(): JSX.Element {}"),
            ["1 The file exports a component, but not a component with the name `Button`. | Rename the file to the name of its main component, and update the imports."],
            "{path}"
        );
    }
}

#[test]
fn file_with_no_exported_component_is_not_a_component() {
    for path in ["src/page/login/Main/column.tsx", "src/component/Table/column.tsx"] {
        assert!(errors(path, "export const COLUMNS = [];\nfunction Cell(): JSX.Element {}").is_empty(), "{path}");
    }
}

#[test]
fn each_other_file_has_the_name_of_its_export() {
    assert_eq!(check("src/module/client-detail/type.ts", file_name::diagnose, "export class ClientDetail {}").len(), 1);
    assert_eq!(check("src/i18n/zh-Hans/page/toolMeta.ts", file_name::diagnose, "").len(), 1);
    assert_eq!(check("src/util/toolMeta.ts", file_name::diagnose, "").len(), 1);
}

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
        [
            "1 The file name `Logger` is not `kebab-case`. Only a file that exports a component, or only one class or function, has the name of that export. | Rename the file to `logger`, and update the imports."
        ]
    );
    assert_eq!(
        errors("src/game/AutobetUtil.ts", "export class AutobetUtil {}\nexport const AutobetGeneratorMode = {};"),
        [
            "1 The file name `AutobetUtil` is not `kebab-case`. Only a file that exports a component, or only one class or function, has the name of that export. | Rename the file to `autobet-util`, and update the imports."
        ]
    );
    assert_eq!(
        errors("src/bonus/BonusPlan.ts", "export type BonusPlan = {};"),
        [
            "1 The file name `BonusPlan` is not `kebab-case`. Only a file that exports a component, or only one class or function, has the name of that export. | Rename the file to `bonus-plan`, and update the imports."
        ]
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
fn component_file_can_have_different_exports() {
    let toast = "export class ToastUtil {}\nexport function Toast(): JSX.Element {\n    return <div />;\n}";
    assert!(errors("src/component/Toast.tsx", toast).is_empty());
    assert_eq!(errors("src/component/toast-item.tsx", toast).len(), 1);
    assert_eq!(errors("src/component/ToastUtil.tsx", toast).len(), 1);
}

#[test]
fn file_with_more_than_one_component_has_the_name_of_one_component() {
    let frame = "export function Frame(): JSX.Element {\n    return <div />;\n}\nexport function Row(): JSX.Element {\n    return <div />;\n}";
    assert!(errors("src/component/Frame.tsx", frame).is_empty());
    assert!(errors("src/component/Row.tsx", frame).is_empty());
    assert_eq!(errors("src/component/frame-part.tsx", frame).len(), 1);
}

#[test]
fn return_type_tells_a_component_from_a_different_function() {
    assert_eq!(errors("src/util/Toast.tsx", "export class ToastUtil {}\nexport function Toast() {}").len(), 1);
    let toast = "export function Toast(): JSX.Element {}\nexport function Decorator(): void {}";
    assert!(errors("src/util/Toast.tsx", toast).is_empty());
}
