use std::path::Path;

use ian_lint::rule::ts::ajax_import::diagnose;
use ian_lint_core::file::ts::TsFile;

fn lines(path: &str, source: &str) -> Vec<u32> {
    let path = Path::new(path);
    let found = diagnose(path, &TsFile::parse(path, source).unwrap());
    found.iter().map(|item| item.line).collect()
}

const VALUES: &str = "\
import {clientListAjax} from \"util/ajax/api/client\";
import {type ClientRequest, clientCreateAjax} from \"util/ajax/api/client\";
import * as client from \"util/ajax/api/client\";
export {clientDeleteAjax} from \"util/ajax/api/client\";
export * from \"util/ajax/api/client\";
const lazy = import(\"util/ajax/api/client\");
import \"util/ajax/api/client\";
";

#[test]
fn the_index_of_a_module_and_a_test_file_can_import_a_value() {
    assert!(lines("src/module/clients/index.ts", VALUES).is_empty());
    assert!(lines("tests/module/clients/index.test.ts", VALUES).is_empty());
}

#[test]
fn a_type_import_and_a_different_path_pass() {
    let source = "\
import type {ClientRequest} from \"util/ajax/api/client\";
import {type ClientRequest, type ClientResponse} from \"util/ajax/api/client\";
export type {ClientRequest} from \"util/ajax/api/client\";
import {ClientTitle} from \"util/ajax/shared-type\";
import {errorKey} from \"util/ajax/error-message\";
";
    assert!(lines("src/page/login/context.ts", source).is_empty());
}

#[test]
fn a_relative_path_is_checked() {
    assert_eq!(lines("src/page/login/context.ts", "import {clientListAjax} from \"../../util/ajax/api/client\";\n"), [1]);
    assert_eq!(
        lines("src/util/ajax/api/team.ts", "import {clientListAjax} from \"./client\";\nimport {x} from \"../shared-type\";\n"),
        [1]
    );
}

#[test]
fn a_value_import_in_a_different_file_fails() {
    for path in ["src/page/login/context.ts", "src/module/clients/util.ts", "src/module/index.ts", "src/util/ajax/api/team.ts"] {
        let path = Path::new(path);
        let found = diagnose(path, &TsFile::parse(path, VALUES).unwrap());
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, [1, 2, 3, 4, 5, 6, 7], "{}", path.display());
        assert_eq!(found[0].rule.id, "ajax-import");
        assert_eq!(found[0].problem, "`util/ajax/api/client` imports a value of a service file outside the `index.ts` of a module.");
    }
}

#[test]
fn the_error_is_at_the_path_and_a_file_outside_src_is_not_checked() {
    let path = Path::new("src/page/login/context.ts");
    let found = diagnose(path, &TsFile::parse(path, VALUES).unwrap());
    let columns: Vec<_> = found.iter().map(|item| item.column).collect();
    assert_eq!(columns, [30, 52, 25, 32, 15, 21, 8]);
    assert!(lines("vite.config.ts", VALUES).is_empty());
}
