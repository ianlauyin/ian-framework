// The file has no exported function with a name that starts with `{name}` and ends with `Request`.
// The function `{found}` does not have a name that starts with `{name}` and ends with `Request`.
// Name the function from the path of the file and the name of the handler, and end the name with `Request`.
// Why a lint rule: The name of a call gives its handler file and its handler.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::PackageRelativePath;
use crate::file::ts::ParsedTypeScriptFile;
use crate::file::ts::kind::TsNodeKind;
use crate::file::ts::node::NodeIndex;
use crate::file::ts::node::TsNode;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "api-service-function-name",
    reason: Some("The name of a call gives its handler file and its handler."),
};

const SUFFIX: &str = "Request";
const FIX: &str = "Name the function from the path of the file and the name of the handler, and end the name with `Request`.";

pub fn diagnose(path: &Path, file: &ParsedTypeScriptFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = PackageRelativePath::new(path, srcs);
    let parts = place.parts();
    let ["api", "services", rest @ ..] = &*parts else {
        return Vec::new();
    };
    if rest.is_empty() {
        return Vec::new();
    }
    let prefix = lower_first(&pascal_case(rest));
    let mut diagnostics = Vec::new();
    let mut has_function = false;
    for (function, statement, exported) in declarations(file) {
        let TsNodeKind::Function(function) = file.kind(function) else {
            continue;
        };
        let Some(name) = function.name.as_ref().filter(|_| exported && !function.is_arrow) else {
            continue;
        };
        has_function = true;
        let name = name.text.as_str();
        let handler = name.strip_prefix(prefix.as_str()).and_then(|tail| tail.strip_suffix(SUFFIX));
        if !handler.is_some_and(|handler| !handler.starts_with(char::is_lowercase)) {
            diagnostics.push(Diagnostic::ian_project_lint(
                path,
                statement.line,
                statement.column,
                RULE,
                format!("The function `{name}` does not have a name that starts with `{prefix}` and ends with `{SUFFIX}`."),
                FIX,
            ));
        }
    }
    if !has_function {
        diagnostics.push(Diagnostic::ian_project_lint(
            path,
            1,
            1,
            RULE,
            format!("The file has no exported function with a name that starts with `{prefix}` and ends with `{SUFFIX}`."),
            FIX,
        ));
    }
    diagnostics
}

fn pascal_case(parts: &[&str]) -> String {
    let mut out = String::new();
    for part in parts {
        let part = part.split('.').next().unwrap_or(part);
        for word in part.split(['-', '_']) {
            let mut chars = word.chars();
            let Some(first) = chars.next() else {
                continue;
            };
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

fn lower_first(name: &str) -> String {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    first.to_lowercase().chain(chars).collect()
}

/// The nodes directly in the node at `index`, in the order of the source.
fn children(file: &ParsedTypeScriptFile, index: NodeIndex) -> impl Iterator<Item = (NodeIndex, &TsNode)> {
    let descendants = file.nodes.iter().enumerate().skip(index + 1).take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}

/// The top-level declarations, and if each is exported with `export`.
fn declarations(file: &ParsedTypeScriptFile) -> impl Iterator<Item = (NodeIndex, &TsNode, bool)> {
    children(file, 0).filter_map(move |(index, node)| {
        if matches!(node.kind, TsNodeKind::Export) {
            children(file, index).next().map(|(declaration, exported)| (declaration, exported, true))
        } else {
            Some((index, node, false))
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::Diagnostic;
    use crate::rule::ts::tests::with_srcs;
    use std::path::{Path, PathBuf};

    const PATH: &str = "web/src/api/services/account_setting.ts";

    fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
        with_srcs(Path::new(path), source, &[PathBuf::from("web/src")], diagnose)
    }

    const SOURCE: &str = "\
import {requestApiJson} from \"ian-framework-frontend\";

export interface AccountSettingsRequest {
    username: string;
}

export interface ImageUploadResponse {
    url: string;
}

export function accountSettingUpdateRequest(request: AccountSettingsRequest) {
    return requestApiJson(\"/account/settings\", \"PUT\", request);
}

export function accountSettingLogoUploadRequest(file: ParsedSourceFile) {}
";

    #[test]
    fn a_service_file_with_the_names_of_its_path_passes() {
        assert!(diagnostics(PATH, SOURCE).is_empty());
    }

    #[test]
    fn a_file_with_one_function_that_has_the_name_of_its_path_passes() {
        let found = diagnostics("web/src/api/services/account/logout.ts", "export function accountLogoutRequest() {}\n");
        assert!(found.is_empty());
    }

    #[test]
    fn a_file_that_is_not_in_the_ajax_tree_passes() {
        let source = "export interface PageRequest {}\n";
        for path in ["web/src/util/ajax/shared-type.ts", "web/src/api/views/account_view.ts", "web/src/util/format.ts"] {
            assert!(diagnostics(path, source).is_empty());
        }
    }

    #[test]
    fn a_function_with_a_different_name_fails() {
        let source = "\
export function accountSettingUpdateRequest() {}
export function settingUpdateRequest() {}
export function accountSettingsUpdateRequest() {}
export function accountSettingUpdate() {}
";
        let found = diagnostics(PATH, source);
        let problems: Vec<_> = found.iter().map(|item| (item.line, item.problem.as_str())).collect();
        assert_eq!(
            problems,
            [
                (2, "The function `settingUpdateRequest` does not have a name that starts with `accountSetting` and ends with `Request`."),
                (
                    3,
                    "The function `accountSettingsUpdateRequest` does not have a name that starts with `accountSetting` and ends with `Request`."
                ),
                (4, "The function `accountSettingUpdate` does not have a name that starts with `accountSetting` and ends with `Request`."),
            ]
        );
        assert_eq!(found[0].rule.id, "api-service-function-name");
        assert_eq!(
            found[0].fix.as_deref().unwrap_or_default(),
            "Name the function from the path of the file and the name of the handler, and end the name with `Request`."
        );
    }

    #[test]
    fn an_access_tier_folder_is_a_part_of_the_name() {
        let found = diagnostics("web/src/api/services/public/account.ts", "export function accountLogoutRequest() {}\n");
        assert_eq!(found.len(), 1);
        assert_eq!(
            found[0].problem,
            "The function `accountLogoutRequest` does not have a name that starts with `publicAccount` and ends with `Request`."
        );
    }

    #[test]
    fn a_file_with_no_exported_function_fails() {
        let found = diagnostics(PATH, "function accountSettingUpdateRequest() {}\n");
        assert_eq!(found.len(), 1);
        assert_eq!(
            found[0].problem,
            "The file has no exported function with a name that starts with `accountSetting` and ends with `Request`."
        );
    }
}
