use std::path::Path;

use ian_lint::rule::ts::relative_import::diagnose;
use ian_lint_core::file::ts::TsFile;

fn lines(path: &str, source: &str) -> Vec<u32> {
    let path = Path::new(path);
    let found = diagnose(path, &TsFile::parse(path, source).unwrap());
    found.iter().map(|item| item.line).collect()
}

#[test]
fn a_relative_path_into_a_shared_folder_fails() {
    let source = "\
import {a} from \"../../util/a\";
import type {B} from \"../../module/clients/type\";
export {t} from \"../../i18n\";
const lazy = import(\"../../util/a\");
import {C} from \"../../component/C\";
";
    assert_eq!(lines("src/page/login/context.ts", source), [1, 2, 3, 4, 5]);
    assert_eq!(lines("src/index.tsx", "import {a} from \"./util/a\";\nimport {Login} from \"./page/login\";\n"), [1, 2]);
}

#[test]
fn a_path_to_a_parent_folder_in_the_same_shared_folder_fails() {
    assert_eq!(lines("src/util/ajax/api/auth/login.ts", "import type {User} from \"../../shared-type\";\n"), [1]);
    assert_eq!(lines("src/component/Select/index.tsx", "import {Icon} from \"../Icon\";\n"), [1]);
    assert_eq!(lines("src/page/login/Main/index.tsx", "import {loginPage} from \"../context\";\n"), [1]);
}

#[test]
fn an_alias_and_a_path_to_a_different_folder_pass() {
    let source = "\
import {a} from \"util/a\";
import {t} from \"i18n\";
import {b} from \"./util/b\";
import {c} from \"../../style/c\";
import type {Dictionary} from \"../../i18n/type\";
";
    assert!(lines("src/page/login/context.ts", source).is_empty());
}

#[test]
fn a_path_in_the_folder_of_the_file_passes() {
    assert!(lines("src/module/clients/index.ts", "import type {ClientsStore} from \"./type\";\n").is_empty());
    assert!(lines("src/module/index.ts", "import {ClientsModule} from \"./clients\";\n").is_empty());
}

#[test]
fn the_module_folder_and_an_alias_target_from_a_file_outside_src_pass() {
    assert!(lines("src/index.tsx", "import \"./module\";\n").is_empty());
    assert!(lines("tests/util/a.test.ts", "import {a} from \"../../src/util/a\";\n").is_empty());
}

#[test]
fn more_than_two_parent_folders_fail() {
    let source = "\
import {a} from \"../../style/a\";
import {b} from \"../../../style/b\";
import {c} from \"../../../..\";
";
    assert_eq!(lines("src/page/login/context.ts", source), [2, 3]);
    assert_eq!(lines("test/page/order/detail/context.test.ts", source), [2, 3]);
    let path = Path::new("src/page/login/context.ts");
    let found = diagnose(path, &TsFile::parse(path, source).unwrap());
    assert_eq!(found[0].problem, "`../../../style/b` goes up more than 2 folders.");
}

#[test]
fn a_deep_path_to_an_alias_target_gives_one_error_with_the_alias() {
    let path = Path::new("src/page/order/detail/context.ts");
    let found = diagnose(path, &TsFile::parse(path, "import {a} from \"../../../util/a\";\n").unwrap());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].fix.as_deref(), Some("Import `util/a`."));
}

#[test]
fn the_error_is_at_the_path_and_the_fix_gives_the_alias() {
    let path = Path::new("src/page/login/context.ts");
    let found = diagnose(path, &TsFile::parse(path, "import {a} from \"../../util/a\";\n").unwrap());
    assert_eq!((found[0].line, found[0].column), (1, 17));
    assert_eq!(found[0].rule.id, "relative-import");
    assert_eq!(found[0].problem, "`../../util/a` is a relative path to a file that has an alias.");
    assert_eq!(found[0].fix.as_deref(), Some("Import `util/a`."));
}
