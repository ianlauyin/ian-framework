use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::path::Place;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "ajax-name",
    reason: Some("The name of a call gives its handler file and its handler."),
};

const SUFFIX: &str = "Ajax";
const FIX: &str = "Name the function from the path of the file and the name of the handler, and end the name with `Ajax`.";

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let place = Place::new(path);
    let parts = place.parts();
    let ["util", "ajax", "api", rest @ ..] = parts.as_slice() else { return Vec::new() };
    if rest.is_empty() {
        return Vec::new();
    }
    let prefix = lower_first(&pascal_case(rest));
    let mut diagnostics = Vec::new();
    let mut has_function = false;
    for (exported, function) in file.functions() {
        let Some(id) = function.id.as_ref().filter(|_| exported) else { continue };
        has_function = true;
        let name = id.name.as_str();
        let handler = name.strip_prefix(prefix.as_str()).and_then(|tail| tail.strip_suffix(SUFFIX));
        if !handler.is_some_and(|handler| !handler.starts_with(char::is_lowercase)) {
            let (line, column) = file.position(function.span.start);
            let problem = format!("The function `{name}` does not have a name that starts with `{prefix}` and ends with `{SUFFIX}`.");
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, FIX));
        }
    }
    if !has_function {
        let problem = format!("The file has no exported function with a name that starts with `{prefix}` and ends with `{SUFFIX}`.");
        diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, FIX));
    }
    diagnostics
}

fn pascal_case(parts: &[&str]) -> String {
    let mut out = String::new();
    for part in parts {
        let part = part.split('.').next().unwrap_or(part);
        for word in part.split(['-', '_']) {
            let mut chars = word.chars();
            let Some(first) = chars.next() else { continue };
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

fn lower_first(name: &str) -> String {
    let mut chars = name.chars();
    let Some(first) = chars.next() else { return String::new() };
    first.to_lowercase().chain(chars).collect()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use ian_lint_core::diagnostic::Diagnostic;

    use super::diagnose;
    use crate::ts::tests::with_source;

    const PATH: &str = "src/util/ajax/api/account_setting.ts";

    fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
        with_source(Path::new(path), source, diagnose)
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
        let found = diagnostics("src/util/ajax/api/account/logout.ts", "export function accountLogoutAjax() {}\n");
        assert!(found.is_empty());
    }

    #[test]
    fn a_file_that_is_not_in_the_ajax_tree_passes() {
        let source = "export interface PageRequest {}\n";
        for path in ["src/util/ajax/shared-type.ts", "src/util/ajax/view/account_view.ts", "src/util/format.ts"] {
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
        let problems: Vec<_> = found.iter().map(|item| (item.line, item.problem.as_str())).collect();
        assert_eq!(
            problems,
            [
                (2, "The function `settingUpdateAjax` does not have a name that starts with `accountSetting` and ends with `Ajax`."),
                (
                    3,
                    "The function `accountSettingsUpdateAjax` does not have a name that starts with `accountSetting` and ends with `Ajax`."
                ),
                (4, "The function `accountSettingUpdate` does not have a name that starts with `accountSetting` and ends with `Ajax`."),
            ]
        );
        assert_eq!(found[0].rule.id, "ajax-name");
        assert_eq!(
            found[0].fix.as_deref().unwrap_or_default(),
            "Name the function from the path of the file and the name of the handler, and end the name with `Ajax`."
        );
    }

    #[test]
    fn an_access_tier_folder_is_a_part_of_the_name() {
        let found = diagnostics("src/util/ajax/api/public/account.ts", "export function accountLogoutAjax() {}\n");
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

    #[test]
    fn the_error_is_at_the_function_and_a_file_outside_src_is_not_checked() {
        let source = "export function logoutAjax() {}\n";
        let found = diagnostics(PATH, source);
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].line, found[0].column), (1, 8));
        for path in ["tests/util/ajax/api/account_setting.ts", "util/ajax/api/account_setting.ts"] {
            assert!(diagnostics(path, source).is_empty());
        }
    }
}
