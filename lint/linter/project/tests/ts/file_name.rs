use ian_lint::ts::file_name;

use crate::support::check;

const COMPONENT: &str = "export function Login(): JSX.Element {\n    return <div />;\n}";

#[test]
fn ajax_file_has_a_snake_case_name() {
    for path in ["src/util/ajax/api/client_group.ts", "src/util/ajax/api/team/member_invite.ts", "src/util/ajax/view/client_view.ts"] {
        assert!(check(path, file_name::diagnose, "export interface A {}").is_empty(), "{path}");
    }
    assert_eq!(
        check("src/util/ajax/api/client-group.ts", file_name::diagnose, "export function clientGroupAjax(): void {}"),
        ["1 The file name `client-group` is not `snake_case`. | Give the file the name of the Rust file that it copies."]
    );
    assert_eq!(check("src/util/ajax/view/clientView.ts", file_name::diagnose, "").len(), 1);
    // `shared-type.ts` is not a copy of a Rust file.
    assert!(check("src/util/ajax/shared-type.ts", file_name::diagnose, "").is_empty());
    assert_eq!(check("src/util/ajax/shared_type.ts", file_name::diagnose, "").len(), 1);
}

#[test]
fn name_that_a_different_rule_gives_is_not_checked() {
    assert!(check("src/module/client-detail/index.ts", file_name::diagnose, "export class ClientDetailModule {}").is_empty());
    assert!(check("src/i18n/zh-Hans/index.ts", file_name::diagnose, "export const ZH_HANS = {};").is_empty());
    assert!(check("src/page/login/Main/index.tsx", file_name::diagnose, COMPONENT).is_empty());
    assert!(check("src/page/user-layout/home/index.tsx", file_name::diagnose, COMPONENT).is_empty());
}

#[test]
fn each_other_file_has_the_name_of_its_export() {
    assert_eq!(
        check("src/page/login/Main/Form/index.tsx", file_name::diagnose, COMPONENT),
        ["1 The file exports only `Login`, but the folder name is `Form`. | Rename the folder to `Login`, and update the imports."]
    );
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
fn folder_of_an_index_file_has_the_name_of_one_class_or_function() {
    assert!(errors("src/component/Footer/index.tsx", "export function Footer(): JSX.Element {\n    return <div />;\n}").is_empty());
    assert!(errors("src/component/PopupUtil/index.tsx", "export class PopupUtil {}").is_empty());
    assert!(errors("src/util/gameLogo/index.ts", "export function gameLogo() {}").is_empty());
    assert_eq!(
        errors("src/util/game-logo/index.ts", "export function gameLogo() {}"),
        ["1 The file exports only `gameLogo`, but the folder name is `game-logo`. | Rename the folder to `gameLogo`, and update the imports."]
    );
    assert_eq!(errors("src/component/Header/index.tsx", "export function Footer(): JSX.Element {\n    return <div />;\n}").len(), 1);
}

#[test]
fn folder_of_a_different_index_file_is_kebab_case() {
    assert!(errors("src/index.tsx", "setup();").is_empty());
    assert!(errors("src/util/vip-image/index.ts", "export const A = 1;").is_empty());
    assert_eq!(
        errors("src/component/PopupUtil/index.tsx", "export function showOrder() {}\nexport function showNotification() {}"),
        ["1 The folder name `PopupUtil` is not `kebab-case`, and the file does not export only one class, function or component. | Rename the folder to `popup-util`, and update the imports."]
    );
}

#[test]
fn name_of_one_component_with_different_exports() {
    let toast = "export class ToastUtil {}\nexport function Toast(): JSX.Element {\n    return <div />;\n}";
    assert!(errors("src/component/Toast/index.tsx", toast).is_empty());
    assert!(errors("src/component/Toast.tsx", toast).is_empty());
    assert_eq!(
        errors("src/component/toast-item/index.tsx", toast),
        ["1 The file exports only one component, `Toast`, but the folder name is `toast-item`. | Rename the folder to `Toast`, and update the imports."]
    );
}

#[test]
fn more_than_one_component_is_kebab_case() {
    let frame = "export function Frame(): JSX.Element {\n    return <div />;\n}\nexport function Row(): JSX.Element {\n    return <div />;\n}";
    assert!(errors("src/component/frame/index.tsx", frame).is_empty());
    assert!(errors("src/component/frame-part.tsx", frame).is_empty());
    assert_eq!(errors("src/component/Frame/index.tsx", frame).len(), 1);
}

#[test]
fn return_type_tells_a_component_from_a_different_function() {
    assert_eq!(errors("src/component/Toast.tsx", "export class ToastUtil {}\nexport function Toast() {}").len(), 1);
    let toast = "export function Toast(): JSX.Element {}\nexport function Decorator(): void {}";
    assert!(errors("src/component/Toast.tsx", toast).is_empty());
}
