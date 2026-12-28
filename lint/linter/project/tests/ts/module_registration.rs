use std::path::Path;

use ian_lint::rule::ts::module_registration::diagnose;
use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;

fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
    let path = Path::new(path);
    diagnose(path, &TsFile::parse(path, source).unwrap())
}

const SOURCE: &str = "\
import {registerModule} from \"ian-framework-fe\";
import {UserSettingModule} from \"./user-setting\";

declare module \"ian-framework-fe\" {
    interface ModuleMap {
        userSetting: UserSettingModule;
    }
}

registerModule(\"userSetting\", new UserSettingModule());
";

#[test]
fn a_module_index_with_the_registration_shape_passes() {
    assert!(diagnostics("src/module/index.ts", SOURCE).is_empty());
}

#[test]
fn a_file_that_is_not_the_module_index_passes() {
    for path in ["src/module/user-setting/index.ts", "src/util/index.ts"] {
        assert!(diagnostics(path, "const other = 1;\n").is_empty());
    }
}

#[test]
fn a_module_index_with_a_bad_import_fails() {
    for line in [
        "import {UserSettingModule} from \"./types\";",
        "import {UserSettingModule} from \"module/user-setting\";",
        "import {UserSettingModule} from \"./user/setting\";",
        "import type {UserSettingModule} from \"./user-setting\";",
        "import {UserSettingModule as Module} from \"./user-setting\";",
        "import {Module} from \"ian-framework-fe\";",
    ] {
        let source = SOURCE.replace("import {UserSettingModule} from \"./user-setting\";", line);
        let found = diagnostics("src/module/index.ts", &source);
        assert!(
            found
                .iter()
                .any(|item| item.problem == format!("The import from `{}` is not only `registerModule` or only the class of a module.", import_source(line)))
        );
        assert_eq!(found[0].rule.id, "module-registration");
    }
}

#[test]
fn a_module_index_without_the_register_import_or_module_map_fails() {
    let source = SOURCE.replace("import {registerModule} from \"ian-framework-fe\";\n", "").replace(
        "declare module \"ian-framework-fe\" {\n    interface ModuleMap {\n        userSetting: UserSettingModule;\n    }\n}\n\n",
        "",
    );
    let found = diagnostics("src/module/index.ts", &source);
    let problems: Vec<_> = found.iter().map(|item| item.problem.as_str()).collect();
    assert_eq!(
        problems,
        [
            "`module/index.ts` does not import `registerModule` from `ian-framework-fe`.",
            "`module/index.ts` does not declare the interface `ModuleMap` of `ian-framework-fe`.",
        ]
    );
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Add `import {registerModule} from \"ian-framework-fe\";`.");
    assert_eq!(
        found[1].fix.as_deref().unwrap_or_default(),
        "Add `declare module \"ian-framework-fe\"` with only `interface ModuleMap`, and give the interface one member for each module."
    );
}

#[test]
fn a_module_index_without_a_registration_fails() {
    let source = SOURCE.replace("registerModule(\"userSetting\", new UserSettingModule());\n", "");
    let found = diagnostics("src/module/index.ts", &source);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 2);
    assert_eq!(found[0].problem, "`module/index.ts` imports `UserSettingModule`, but does not register it as `userSetting`.");
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Add `registerModule(\"userSetting\", new UserSettingModule());`.");
}

#[test]
fn a_module_index_with_a_wrong_registration_fails() {
    for line in [
        "registerModule(\"settings\", new UserSettingModule());",
        "registerModule(\"userSetting\", new OtherModule());",
        "registerModule(\"userSetting\", new UserSettingModule(1));",
        "registerModule(\"userSetting\");",
    ] {
        let source = SOURCE.replace("registerModule(\"userSetting\", new UserSettingModule());", line);
        let found = diagnostics("src/module/index.ts", &source);
        assert!(
            found
                .iter()
                .any(|item| item.problem == "`module/index.ts` imports `UserSettingModule`, but does not register it as `userSetting`.")
        );
    }
}

#[test]
fn other_code_in_a_module_index_fails() {
    for line in ["const helper = 1;", "export const other = 1;", "interface Local {}"] {
        let source = format!("{SOURCE}\n{line}\n");
        let found = diagnostics("src/module/index.ts", &source);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].problem, "`module/index.ts` has code that does not register a module.");
        assert_eq!(
            found[0].fix.as_deref().unwrap_or_default(),
            "Keep only the imports, the `ModuleMap` declaration, and the `registerModule` calls. Move the other code to a module or to `util/`."
        );
    }
}

fn import_source(line: &str) -> &str {
    line.rsplit_once("from \"").and_then(|(_, rest)| rest.strip_suffix("\";")).unwrap_or("")
}
