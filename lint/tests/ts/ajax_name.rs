use std::path::{Path, PathBuf};

use crate::source::with_srcs;
use ian_lint::diagnostic::Diagnostic;
use ian_lint::rule::ts::ajax_name::diagnose;

const PATH: &str = "web/src/util/ajax/api/account_setting.ts";

fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
    with_srcs(
        Path::new(path),
        source,
        &[PathBuf::from("web/src")],
        diagnose,
    )
}

const SOURCE: &str = "\
import {ajax} from \"ian-framework-fe\";

export interface AccountSettingsRequest {
    username: string;
}

export interface ImageUploadResponse {
    url: string;
}

export function accountSettingUpdateAjax(request: AccountSettingsRequest) {
    return ajax(\"/account/settings\", \"PUT\", request);
}

export function accountSettingLogoUploadAjax(file: File) {}
";

#[test]
fn a_service_file_with_the_names_of_its_path_passes() {
    assert!(diagnostics(PATH, SOURCE).is_empty());
}

#[test]
fn a_file_with_one_function_that_has_the_name_of_its_path_passes() {
    let found = diagnostics(
        "web/src/util/ajax/api/account/logout.ts",
        "export function accountLogoutAjax() {}\n",
    );
    assert!(found.is_empty());
}

#[test]
fn a_file_that_is_not_in_the_ajax_tree_passes() {
    let source = "export interface PageRequest {}\n";
    for path in [
        "web/src/util/ajax/shared-type.ts",
        "web/src/util/ajax/view/account_view.ts",
        "web/src/util/format.ts",
    ] {
        assert!(diagnostics(path, source).is_empty());
    }
}

#[test]
fn a_function_with_a_different_name_fails() {
    let source = "\
export function accountSettingUpdateAjax() {}
export function settingUpdateAjax() {}
export function accountSettingsUpdateAjax() {}
export function accountSettingUpdate() {}
";
    let found = diagnostics(PATH, source);
    let problems: Vec<_> = found
        .iter()
        .map(|item| (item.line, item.problem.as_str()))
        .collect();
    assert_eq!(
        problems,
        [
            (
                2,
                "The function `settingUpdateAjax` does not have a name that starts with `accountSetting` and ends with `Ajax`."
            ),
            (
                3,
                "The function `accountSettingsUpdateAjax` does not have a name that starts with `accountSetting` and ends with `Ajax`."
            ),
            (
                4,
                "The function `accountSettingUpdate` does not have a name that starts with `accountSetting` and ends with `Ajax`."
            ),
        ]
    );
    assert_eq!(found[0].rule.id, "ajax-name");
    assert_eq!(
        found[0].fix,
        "Name the function from the path of the file and the name of the handler, and end the name with `Ajax`."
    );
}

#[test]
fn an_access_tier_folder_is_a_part_of_the_name() {
    let found = diagnostics(
        "web/src/util/ajax/api/public/account.ts",
        "export function accountLogoutAjax() {}\n",
    );
    assert_eq!(found.len(), 1);
    assert_eq!(
        found[0].problem,
        "The function `accountLogoutAjax` does not have a name that starts with `publicAccount` and ends with `Ajax`."
    );
}

#[test]
fn a_file_with_no_exported_function_fails() {
    let found = diagnostics(PATH, "function accountSettingUpdateAjax() {}\n");
    assert_eq!(found.len(), 1);
    assert_eq!(
        found[0].problem,
        "The file has no exported function with a name that starts with `accountSetting` and ends with `Ajax`."
    );
}
