use std::path::Path;

use ian_lint::rule::ts::import_boundary::diagnose;
use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;

fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
    let path = Path::new(path);
    diagnose(path, &TsFile::parse(path, source).unwrap())
}

fn problems(path: &str, source: &str) -> Vec<(u32, String)> {
    diagnostics(path, source).into_iter().map(|item| (item.line, item.problem)).collect()
}

#[test]
fn the_index_in_the_src_folder_imports_only_the_module_folder() {
    let source = "\
import \"./module\";
import \"module/account\";
import {cartModule} from \"./module/cart\";
";
    let lines: Vec<_> = diagnostics("src/index.tsx", source).iter().map(|item| item.line).collect();
    assert_eq!(lines, [2, 3]);
}

#[test]
fn the_index_in_the_module_folder_passes() {
    let source = "\
import {AccountModule} from \"./account\";
import {CartModule} from \"module/cart\";
";
    assert!(diagnostics("src/module/index.ts", source).is_empty());
}

#[test]
fn a_file_in_the_same_module_passes() {
    let source = "\
import type {AccountStore} from \"./types\";
import {format} from \"module/account/format\";
";
    assert!(diagnostics("src/module/account/index.ts", source).is_empty());
}

#[test]
fn a_type_import_passes() {
    let source = "\
import type {AccountStore} from \"module/account/types\";
import {type AccountStore, type AccountState} from \"module/account/types\";
export type {AccountStore} from \"module/account/types\";
export type * from \"module/account/types\";
import type {LoginStore} from \"page/login/type\";
import type {Props} from \"component/Button\";
";
    for path in [
        "src/page/login/context.ts",
        "src/component/Card/index.tsx",
        "src/util/format.ts",
        "src/i18n/en/index.ts",
        "src/module/cart/index.ts",
    ] {
        assert!(diagnostics(path, source).is_empty(), "{path}");
    }
}

#[test]
fn an_import_with_a_type_and_a_value_fails() {
    assert_eq!(
        diagnostics("src/page/login/context.ts", "import {type AccountStore, accountModule} from \"module/account\";\n").len(),
        1
    );
}

#[test]
fn an_import_of_a_different_folder_passes() {
    let source = "\
import {format} from \"util/format\";
import {Card} from \"component/Card\";
import {Module} from \"ian-framework-fe\";
import {modulePath} from \"module-path\";
import {loginPage} from \"../context\";
";
    assert!(diagnostics("src/page/login/Main/index.tsx", source).is_empty());
}

#[test]
fn an_import_of_a_module_in_a_different_file_fails() {
    let source = "\
import {accountModule} from \"module/account\";
export {cartModule} from \"module/cart\";
export * from \"../../../module/cart\";
import \"../../../module\";
const lazy = import(\"module/account\");
";
    let found = diagnostics("src/page/login/Main/index.tsx", source);
    let lines: Vec<_> = found.iter().map(|item| item.line).collect();
    assert_eq!(lines, [1, 2, 3, 4, 5]);
    assert_eq!(found[0].rule.id, "import-boundary");
    assert_eq!(found[0].problem, "Only `module/index.ts` can import a value from `module/account`.");
    assert_eq!(
        found[0].fix.as_deref().unwrap_or_default(),
        "Call an action through `this.appModules`. Read the store with `moduleState`. For a type, use `import type`."
    );
}

#[test]
fn a_different_module_and_a_nested_index_fail() {
    assert_eq!(diagnostics("src/module/account/index.ts", "import {cartModule} from \"../cart\";\n").len(), 1);
    assert_eq!(diagnostics("src/page/index.tsx", "import {cartModule} from \"module/cart\";\n").len(), 1);
    assert_eq!(diagnostics("src/App.tsx", "import {cartModule} from \"./module/cart\";\n").len(), 1);
}

#[test]
fn a_relative_path_out_of_the_src_folder_passes() {
    assert!(diagnostics("src/page/login/context.ts", "import {x} from \"../../../../module/account\";\n").is_empty());
}

#[test]
fn a_file_outside_the_src_folder_is_checked() {
    assert_eq!(diagnostics("script/account.ts", "import {AccountModule} from \"module/account\";\n").len(), 1);
}

#[test]
fn a_relative_path_in_a_file_outside_the_src_folder_passes() {
    let source = "import {a} from \"../module/account\";\nimport {b} from \"../src/module/account\";\n";
    assert!(diagnostics("script/account.ts", source).is_empty());
}

#[test]
fn a_test_file_passes() {
    assert!(diagnostics("test/module/account/index.test.ts", "import {AccountModule} from \"module/account\";\n").is_empty());
}

#[test]
fn a_permitted_import_passes() {
    let component = "import {i18n} from \"i18n\";\nimport {Icon} from \"../Icon\";\nimport {formatMoney} from \"util/money\";\nimport {Show} from \"solid-js\";\n";
    assert!(problems("src/component/Button/index.tsx", component).is_empty());
    let page = "import {Button} from \"component/Button\";\nimport {mainPage} from \"../context\";\n";
    assert!(problems("src/page/login/Main/index.tsx", page).is_empty());
    let test = "import {Button} from \"component/Button\";\nimport {loginPage} from \"page/login/context\";\n";
    assert!(problems("tests/util/money.test.ts", test).is_empty());
}

#[test]
fn a_denied_import_fails() {
    let source = "import {Store} from \"page/login/type\";\nexport * from \"../../module/clients\";\n";
    assert_eq!(
        problems("src/component/Button/index.tsx", source),
        [
            (1, "`component/` must not import a value from `page/login/type`.".to_owned()),
            (2, "`component/` must not import a value from `../../module/clients`.".to_owned()),
        ]
    );
    let imports = "import {Button} from \"component/Button\";\nconst page = import(\"page/login/context\");\nimport {x} from \"module/clients\";\n";
    for path in ["src/util/money.ts", "src/i18n/en/index.ts"] {
        let lines = problems(path, imports);
        assert_eq!(lines.iter().map(|(line, _)| *line).collect::<Vec<_>>(), [1, 2, 3], "{path}");
    }
    let found = problems("src/module/clients/index.ts", imports);
    assert_eq!(found.iter().map(|(line, _)| *line).collect::<Vec<_>>(), [1, 2]);
}

#[test]
fn the_error_is_at_the_path_and_a_file_outside_src_can_import_a_component() {
    let source = "import {Store} from \"page/login/type\";\nexport * from \"../../module/clients\";\n";
    let found = diagnostics("src/component/Button/index.tsx", source);
    assert_eq!(found.iter().map(|item| item.column).collect::<Vec<_>>(), [21, 15]);
    assert!(problems("util/money.ts", "import {Button} from \"component/Button\";\n").is_empty());
}
