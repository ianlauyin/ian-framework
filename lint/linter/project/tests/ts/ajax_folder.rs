use std::path::Path;

use ian_lint::rule::ts::ajax_folder::diagnose;
use ian_lint_core::file::ts::TsFile;

fn problems(path: &str, source: &str) -> Vec<(u32, u32, String)> {
    let path = Path::new(path);
    let found = diagnose(path, &TsFile::parse(path, source).unwrap());
    found.into_iter().map(|item| (item.line, item.column, item.problem)).collect()
}

#[test]
fn only_the_known_files_and_folders_are_in_the_ajax_folder() {
    for path in [
        "src/util/ajax/error-message.ts",
        "src/util/ajax/shared-type/policy/life.ts",
        "src/util/ajax/api/team/client.ts",
        "src/util/ajax/shared-type/client-view.ts",
        "src/util/shared-types.ts",
        "test/util/ajax/client.test.ts",
    ] {
        assert_eq!(problems(path, ""), [], "{path}");
    }
    for name in ["shared-type.ts", "client.ts", "view/client-view.ts"] {
        let expected = (1, 1, format!("`util/ajax` must not have the file `{name}`."));
        assert_eq!(problems(&format!("src/util/ajax/{name}"), ""), [expected]);
    }
}

#[test]
fn an_ajax_file_imports_only_from_the_ajax_folder_and_the_framework() {
    let source = "\
import {ajax} from \"ian-framework-fe\";
import type {Title} from \"util/ajax/shared-type/title\";
import type {FundView} from \"../shared-type/fund-view\";
import type {Tag} from \"util/policy-tag\";
import {type Dictionary} from \"i18n\";
export type {Tag} from \"../../policy-tag\";
import {z} from \"zod\";
import type {A} from \"util/ajax-type\";
";
    let expected = [(4, 24, "util/policy-tag"), (5, 31, "i18n"), (6, 24, "../../policy-tag"), (7, 17, "zod"), (8, 22, "util/ajax-type")];
    let expected = expected.map(|(line, column, path)| (line, column, format!("A file in `util/ajax` must not import from `{path}`.")));
    assert_eq!(problems("src/util/ajax/api/client.ts", source), expected);
    assert_eq!(problems("src/util/client.ts", source), []);
}
