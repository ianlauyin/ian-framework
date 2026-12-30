use std::path::Path;

use ian_lint::rule::ts::framework_import::diagnose;
use ian_lint_core::file::ts::TsFile;

fn lines(path: &str, source: &str) -> Vec<u32> {
    let path = Path::new(path);
    let found = diagnose(path, &TsFile::parse(path, source).unwrap());
    found.iter().map(|item| item.line).collect()
}

const SOURCE: &str = "\
import {ajax} from \"ian-framework-fe\";
import {type ModuleState, upload as send} from \"ian-framework-fe\";
";

#[test]
fn a_service_file_and_a_test_file_can_import_ajax() {
    assert!(lines("src/util/ajax/api/account/login.ts", SOURCE).is_empty());
    assert!(lines("tests/util/ajax.test.ts", SOURCE).is_empty());
}

#[test]
fn each_other_file_cannot_import_ajax_or_upload() {
    for path in ["src/module/clients/index.ts", "src/page/login/context.ts", "src/util/ajax/shared-type/client.ts", "src/util/ajax.ts"] {
        assert_eq!(lines(path, SOURCE), [1, 2], "{path}");
    }
}

#[test]
fn a_type_import_a_different_name_and_a_different_package_pass() {
    let source = "\
import type {ajax} from \"ian-framework-fe\";
import {type ajax as Ajax, downloadFile, Logger} from \"ian-framework-fe\";
import {ajax, upload} from \"util/request\";
";
    assert!(lines("src/module/clients/index.ts", source).is_empty());
}

#[test]
fn only_a_component_cannot_import_module_state() {
    let source = "import {createStorage, moduleState as state} from \"ian-framework-fe\";\n";
    let path = Path::new("src/component/Button/index.tsx");
    let found = diagnose(path, &TsFile::parse(path, source).unwrap());
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].line, found[0].column), (1, 24));
    assert_eq!(found[0].problem, "A file in `component` imports `moduleState` from `ian-framework-fe`.");
    assert!(lines("src/page/login/Main/index.tsx", source).is_empty());
}

#[test]
fn the_error_is_at_the_name_and_a_file_outside_src_is_not_checked() {
    let path = Path::new("src/util/ajax.ts");
    let found = diagnose(path, &TsFile::parse(path, SOURCE).unwrap());
    assert_eq!((found[1].line, found[1].column), (2, 27));
    assert_eq!(found[1].problem, "A file outside `util/ajax/api` imports `upload` from `ian-framework-fe`.");
    assert!(lines("vite.config.ts", SOURCE).is_empty());
}
