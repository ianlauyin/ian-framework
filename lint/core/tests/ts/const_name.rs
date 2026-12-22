use ian_lint_core::lint::shared_rules::ts::const_name;

use crate::support::{COMPONENT, check};

#[test]
fn correct_names_pass() {
    let source = r#"
const MIN_AMOUNT = 0.01;
const DEFAULT_TAB: Tab = {id: 1};
export const GAME_TAGS = {SSC: "hot"};
export const PageContext = createContext<Page>();
export const mainPage = registerPage(new MainPage());
export const [MainProvider, useMain] = createMain();
export const useLazyPanel = lazyPanel.use;
export const MainProvider2 = MainContext.Provider;
const Login = async(() => import("module/login/Main"), "Main");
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
export function Footer(props: Props) {
    const localValue = 1;
    return <div id="main-footer" />;
}
"#;
    assert_eq!(check(COMPONENT, const_name::diagnose, source), Vec::<String>::new());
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
        check(COMPONENT, const_name::diagnose, source),
        [
            "2 `minAmount` is a top-level `const` value, but is not `ALL_UPPER`. | Rename it to `MIN_AMOUNT`, and update its uses.",
            "3 `DiceStrategy` is a top-level `const` value, but is not `ALL_UPPER`. | Rename it to `DICE_STRATEGY`, and update its uses.",
            "4 `preference` is a top-level `const` value, but is not `ALL_UPPER`. | Rename it to `PREFERENCE`, and update its uses.",
            "5 `PCEggPickOddsMap` is a top-level `const` value, but is not `ALL_UPPER`. | Rename it to `PC_EGG_PICK_ODDS_MAP`, and update its uses.",
            "6 `GameTags` is a top-level `const` value, but is not `ALL_UPPER`. | Rename it to `GAME_TAGS`, and update its uses.",
            "7 `DrawCategoryView` is a top-level `const` value, but is not `ALL_UPPER`. | Rename it to `DRAW_CATEGORY_VIEW`, and update its uses.",
        ]
    );
}

#[test]
fn component_and_context_must_be_pascal_case() {
    let source = "
const pageContext = createContext<Page>();
const campaignAward = lazy(() => import(\"./Award\"));
const login = async(() => import(\"module/login/Main\"), \"Main\");
export const mainProvider = mainModule.Provider;
";
    assert_eq!(
        check(COMPONENT, const_name::diagnose, source),
        [
            "2 `pageContext` is a context, but is not `PascalCase`. | Rename it to `PageContext`, and update its uses.",
            "3 `campaignAward` is a component, but is not `PascalCase`. | Rename it to `CampaignAward`, and update its uses.",
            "4 `login` is a component, but is not `PascalCase`. | Rename it to `Login`, and update its uses.",
            "5 `mainProvider` is a component, but is not `PascalCase`. | Rename it to `MainProvider`, and update its uses.",
        ]
    );
}

#[test]
fn page_must_be_camel_case() {
    let alias = "import {registerPage as register} from \"ian-framework-fe\";\nexport const registerPage = register(new RegisterPage());";
    assert!(check(COMPONENT, const_name::diagnose, alias).is_empty());

    let source = "export const MAIN_PAGE = registerPage(new MainPage());";
    assert_eq!(
        check(COMPONENT, const_name::diagnose, source),
        ["1 `MAIN_PAGE` is a page, but is not `camelCase`. | Rename it to `mainPage`, and update its uses."]
    );
}

#[test]
fn ignore_comment_is_obeyed() {
    let source = "// ian-lint-ignore --rule const-name: the vite config reads this name\nexport const envConfig = {};";
    assert!(check(COMPONENT, const_name::diagnose, source).is_empty());
}
