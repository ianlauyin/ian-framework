use std::path::Path;

use ian_lint::rule::ts::module_definition::diagnose;
use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;

fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
    let path = Path::new(path);
    diagnose(path, &TsFile::parse(path, source).unwrap())
}

const SOURCE: &str = "\
import {Module} from \"ian-framework-fe\";
import type {UserSettingStore} from \"./type\";

export class UserSettingModule extends Module<UserSettingStore, \"userSetting\"> {
    protected initialStore(): UserSettingStore {
        return {name: null};
    }
}
";

#[test]
fn a_module_with_the_class_passes() {
    assert!(diagnostics("src/module/user-setting/index.ts", SOURCE).is_empty());
}

#[test]
fn a_file_that_is_not_the_index_of_a_module_passes() {
    let source = "export interface UserSettingStore {}\n";
    for path in ["src/module/user-setting/type.ts", "src/module/index.ts", "src/util/index.ts"] {
        assert!(diagnostics(path, source).is_empty());
    }
}

#[test]
fn a_type_in_the_index_of_a_module_fails() {
    let source = SOURCE.replace("export class", "interface Local {}\nexport type Name = string;\nexport class");
    let found = diagnostics("src/module/user-setting/index.ts", &source);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].line, 4);
    assert_eq!(found[0].rule.id, "module-definition");
    assert_eq!(found[0].problem, "The type `Local` is in the `index.ts` of a module.");
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Move the type to `type.ts`.");
    assert_eq!(found[1].line, 5);
}

#[test]
fn a_module_with_a_different_class_fails() {
    let source = "\
import {Module} from \"ian-framework-fe\";
import type {Store} from \"./type\";

export class Settings extends Module<Store> {}
";
    let found = diagnostics("src/module/user-setting/index.ts", source);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 1);
    assert_eq!(found[0].problem, "The module has no exported class `UserSettingModule` that extends `Module`.");
    assert_eq!(
        found[0].fix.as_deref().unwrap_or_default(),
        "Write the module as `export class UserSettingModule extends Module<UserSettingStore, \"userSetting\">`."
    );
}

#[test]
fn a_module_with_no_module_import_fails() {
    let source = SOURCE.replace("import {Module}", "import {Module as Base}");
    let found = diagnostics("src/module/user-setting/index.ts", &source);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].problem, "The module does not import `Module` from `ian-framework-fe`.");
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Import `Module` from `ian-framework-fe`, with no alias.");
}

#[test]
fn other_code_in_the_index_of_a_module_fails() {
    for line in [
        "const helper = 1;",
        "const initialStore: UserSettingStore = {name: null};",
        "const noRates = (): Record<string, number> => ({});",
        "export const other = 1;",
        "function helper() {}",
    ] {
        let source = format!("{SOURCE}\n{line}\n");
        let found = diagnostics("src/module/user-setting/index.ts", &source);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].problem, "The `index.ts` of a module has code that is not the module class.");
        assert_eq!(
            found[0].fix.as_deref().unwrap_or_default(),
            "Move the code into the module class, or to a different file of the module."
        );
    }
}
