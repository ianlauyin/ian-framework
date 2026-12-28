use ian_lint::rule::ts::top_level_name_case;

use crate::support::COMPONENT;
use crate::support::check;

#[test]
fn correct_names_pass() {
    let source = r#"
import {lazy} from "solid-js";
import {registerPage} from "ian-framework-fe";
const MIN_AMOUNT = 0.01;
const DEFAULT_TAB: Tab = {id: 1};
export const GAME_TAGS = {SSC: "hot"};
export const mainPage = registerPage(new MainPage());
export const [MainProvider, useMain] = createMain();
export const useLazyPanel = lazyPanel.use;
export const MainProvider2 = MainContext.Provider;
const Login = lazy(() => import("module/login/Main"), {export: "Main"});
const Campaign = lazy(async () => import("module/campaign/Main"));
export enum DrawCategoryView {
    SSC = "SSC",
}
let counter = 0;
const format = (value: number) => value.toFixed(2);
const Row = (item: Item) => <tr>{item.name}</tr>;
const parse = ((text: string) => Number(text)) as Parser;
export const MIXED = {
    limit: 1,
    format() {},
};
export function Footer(props: Props): JSX.Element {
    const localValue = 1;
    return <div id="main-footer" />;
}
"#;
    assert_eq!(check(COMPONENT, top_level_name_case::diagnose, source), Vec::<String>::new());
}

#[test]
fn value_const_must_be_all_upper() {
    let source = "
const minAmount = 0.01;
export const DiceStrategy: Config = {};
export const preference = createStorage<Preference>(\"main\");
export const PCEggPickOddsMap = {};
export const GameTags = {SSC: \"hot\"} as const;
export const DrawCategoryView = {SSC: \"SSC\"} as const;
export type DrawCategoryView = (typeof DrawCategoryView)[keyof typeof DrawCategoryView];
";
    assert_eq!(
        check(COMPONENT, top_level_name_case::diagnose, source),
        [
            "2 The constant `minAmount` is not `ALL_UPPER`. | Rename it to `MIN_AMOUNT`, and update its uses.",
            "3 The constant `DiceStrategy` is not `ALL_UPPER`. | Rename it to `DICE_STRATEGY`, and update its uses.",
            "4 The constant `preference` is not `ALL_UPPER`. | Rename it to `PREFERENCE`, and update its uses.",
            "5 The constant `PCEggPickOddsMap` is not `ALL_UPPER`. | Rename it to `PC_EGG_PICK_ODDS_MAP`, and update its uses.",
            "6 The constant `GameTags` is not `ALL_UPPER`. | Rename it to `GAME_TAGS`, and update its uses.",
            "7 The constant `DrawCategoryView` is not `ALL_UPPER`. | Rename it to `DRAW_CATEGORY_VIEW`, and update its uses.",
        ]
    );
}

#[test]
fn component_const_must_be_pascal_case() {
    let source = "import {lazy} from \"solid-js\";
const campaignAward = lazy(() => import(\"./Award\"));
const login = lazy(() => import(\"module/login/Main\"), {export: \"Main\"});
export const mainProvider = mainModule.Provider;
";
    assert_eq!(
        check(COMPONENT, top_level_name_case::diagnose, source),
        [
            "2 The component `campaignAward` is not `PascalCase`. | Rename it to `CampaignAward`, and update its uses.",
            "3 The component `login` is not `PascalCase`. | Rename it to `Login`, and update its uses.",
            "4 The component `mainProvider` is not `PascalCase`. | Rename it to `MainProvider`, and update its uses.",
        ]
    );
}

#[test]
fn page_is_not_checked() {
    let source = "import {registerPage as register} from \"ian-framework-fe\";\nexport const registerPage = register(new RegisterPage());";
    assert!(check(COMPONENT, top_level_name_case::diagnose, source).is_empty());
}

#[test]
fn hook_const_must_be_camel_case() {
    assert_eq!(
        check(COMPONENT, top_level_name_case::diagnose, "export const useLazy_panel = lazyPanel.use;"),
        ["1 The hook `useLazy_panel` is not `camelCase`. | Rename it to `useLazyPanel`, and update its uses."]
    );
}

#[test]
fn function_from_a_different_path_gives_a_constant() {
    let source = "import {lazy} from \"util/lazy\";\nconst Campaign = lazy(() => 1);";
    assert_eq!(
        check(COMPONENT, top_level_name_case::diagnose, source),
        ["2 The constant `Campaign` is not `ALL_UPPER`. | Rename it to `CAMPAIGN`, and update its uses."]
    );
}

#[test]
fn ignore_comment_is_obeyed() {
    let source = "// ian-lint-ignore --rule top-level-name-case: the vite config reads this name\nexport const envConfig = {};";
    assert!(check(COMPONENT, top_level_name_case::diagnose, source).is_empty());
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

#[test]
fn i18n_constants_are_not_checked() {
    let source = "
export const i18n = createLocale();
export const common = {ok: 'OK'};
export function BadName(): string {
    return '';
}
";
    assert_eq!(
        check("src/i18n/index.ts", top_level_name_case::diagnose, source),
        ["4 The function `BadName` is not `camelCase`. | Rename it to `badName`, and update its uses."]
    );
    assert!(check("src/i18n/en/common.ts", top_level_name_case::diagnose, "export const common = {ok: 'OK'};").is_empty());
}
