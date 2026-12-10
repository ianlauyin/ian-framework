use std::path::{Path, PathBuf};

use crate::source::with_srcs;
use ian_lint::diagnostic::Diagnostic;
use ian_lint::rule::ts::module_shape::diagnose;

fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
    with_srcs(
        Path::new(path),
        source,
        &[PathBuf::from("web/src")],
        diagnose,
    )
}

const SOURCE: &str = "\
import {Module} from \"ian-framework-fe\";
import type {UserSettingStore} from \"./type\";

const initialStore: UserSettingStore = {name: null};

export class UserSettingModule extends Module<UserSettingStore> {
    constructor() {
        super(initialStore);
    }
}
";

#[test]
fn a_module_with_the_class_passes() {
    assert!(diagnostics("web/src/module/user-setting/index.ts", SOURCE).is_empty());
}

#[test]
fn a_file_that_is_not_the_index_of_a_module_passes() {
    let source = "export interface UserSettingStore {}\n";
    for path in [
        "web/src/module/user-setting/type.ts",
        "web/src/module/index.ts",
        "web/src/util/index.ts",
    ] {
        assert!(diagnostics(path, source).is_empty());
    }
}

#[test]
fn a_type_in_the_index_of_a_module_fails() {
    let source = SOURCE.replace(
        "const initialStore",
        "interface Local {}\nexport type Name = string;\nconst initialStore",
    );
    let found = diagnostics("web/src/module/user-setting/index.ts", &source);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].line, 4);
    assert_eq!(found[0].rule.id, "module-shape");
    assert_eq!(
        found[0].problem,
        "The type `Local` is in the `index.ts` of a module."
    );
    assert_eq!(found[0].fix, "Move the type to `type.ts`.");
    assert_eq!(found[1].line, 5);
}

#[test]
fn a_module_with_a_different_class_fails() {
    let source = "\
import {Module} from \"ian-framework-fe\";
import type {Store} from \"./type\";

const initialStore: Store = {};

export class Settings extends Module<Store> {}
";
    let found = diagnostics("web/src/module/user-setting/index.ts", source);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 1);
    assert_eq!(
        found[0].problem,
        "The module has no exported class `UserSettingModule` that extends `Module`."
    );
    assert_eq!(
        found[0].fix,
        "Write the module as `export class UserSettingModule extends Module<UserSettingStore>`."
    );
}

#[test]
fn a_module_with_no_module_import_or_no_initial_store_fails() {
    let source = SOURCE
        .replace("import {Module}", "import {Module as Base}")
        .replace("const initialStore: UserSettingStore = {name: null};\n", "");
    let found = diagnostics("web/src/module/user-setting/index.ts", &source);
    let problems: Vec<_> = found.iter().map(|item| item.problem.as_str()).collect();
    assert_eq!(
        problems,
        [
            "The module does not import `Module` from `ian-framework-fe`.",
            "The module has no constant `initialStore`.",
        ]
    );
    assert_eq!(found[0].fix, "Import `Module` from `ian-framework-fe`.");
    assert_eq!(
        found[1].fix,
        "Declare `const initialStore` with the store type from `./type`."
    );
}

#[test]
fn an_initial_store_with_a_type_that_is_not_from_types_fails() {
    for line in [
        "const initialStore = {name: null};",
        "const initialStore: Local = {name: null};",
        "const initialStore: {name: null} = {name: null};",
    ] {
        let source = SOURCE.replace("const initialStore: UserSettingStore = {name: null};", line);
        let found = diagnostics("web/src/module/user-setting/index.ts", &source);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 4);
        assert_eq!(
            found[0].problem,
            "The type of `initialStore` does not come from `./type`."
        );
        assert_eq!(
            found[0].fix,
            "Give `initialStore` the store type from `./type`."
        );
    }
}

#[test]
fn an_initial_store_that_is_a_function_passes() {
    let source = SOURCE.replace(
        "const initialStore: UserSettingStore = {name: null};",
        "const initialStore = (): UserSettingStore => ({name: null});",
    );
    assert!(diagnostics("web/src/module/user-setting/index.ts", &source).is_empty());
}

#[test]
fn other_code_in_the_index_of_a_module_fails() {
    for line in [
        "const helper = 1;",
        "const noRates = (): Record<string, number> => ({});",
        "export const other = 1;",
        "function helper() {}",
    ] {
        let source = format!("{SOURCE}\n{line}\n");
        let found = diagnostics("web/src/module/user-setting/index.ts", &source);
        assert_eq!(found.len(), 1);
        assert_eq!(
            found[0].problem,
            "The `index.ts` of a module has code that is not `initialStore` or the module class."
        );
        assert_eq!(
            found[0].fix,
            "Keep only `initialStore` and the module class in the file."
        );
    }
}
