// The file has no exported function with a name that starts with `{name}` and ends with `Ajax`.
// The function `{found}` does not have a name that starts with `{name}` and ends with `Ajax`.
// Name the function from the path of the file and the name of the handler, and end the name with `Ajax`.
// Why a lint rule: The name of a call gives its handler file and its handler.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::ts::TsFile;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::Node;
use crate::file::ts::node::NodeIndex;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "ajax-name",
    reason: Some("The name of a call gives its handler file and its handler."),
};

const SUFFIX: &str = "Ajax";
const FIX: &str = "Name the function from the path of the file and the name of the handler, and end the name with `Ajax`.";

pub fn diagnose(path: &Path, file: &TsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = Place::new(path, srcs);
    let parts = place.parts();
    let ["util", "ajax", "api", rest @ ..] = &*parts else {
        return Vec::new();
    };
    if rest.is_empty() {
        return Vec::new();
    }
    let prefix = lower_first(&pascal_case(rest));
    let mut diagnostics = Vec::new();
    let mut has_function = false;
    for (function, statement, exported) in declarations(file) {
        let Kind::Function(function) = file.kind(function) else {
            continue;
        };
        let Some(name) = function.name.as_ref().filter(|_| exported && !function.is_arrow) else {
            continue;
        };
        has_function = true;
        let name = name.text.as_str();
        let handler = name.strip_prefix(prefix.as_str()).and_then(|tail| tail.strip_suffix(SUFFIX));
        if !handler.is_some_and(|handler| !handler.starts_with(char::is_lowercase)) {
            diagnostics.push(Diagnostic::ian_lint(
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
        diagnostics.push(Diagnostic::ian_lint(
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
fn children(file: &TsFile, index: NodeIndex) -> impl Iterator<Item = (NodeIndex, &Node)> {
    let descendants = file.nodes.iter().enumerate().skip(index + 1).take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}

/// The top-level declarations, and if each is exported with `export`.
fn declarations(file: &TsFile) -> impl Iterator<Item = (NodeIndex, &Node, bool)> {
    children(file, 0).filter_map(move |(index, node)| {
        if matches!(node.kind, Kind::Export) {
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
    use crate::rule::shared::ts::tests::with_srcs;
    use std::path::{Path, PathBuf};

    const PATH: &str = "web/src/util/ajax/api/account_setting.ts";

    fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
        with_srcs(Path::new(path), source, &[PathBuf::from("web/src")], diagnose)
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
        let found = diagnostics("web/src/util/ajax/api/account/logout.ts", "export function accountLogoutAjax() {}\n");
        assert!(found.is_empty());
    }

    #[test]
    fn a_file_that_is_not_in_the_ajax_tree_passes() {
        let source = "export interface PageRequest {}\n";
        for path in ["web/src/util/ajax/shared-type.ts", "web/src/util/ajax/view/account_view.ts", "web/src/util/format.ts"] {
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
        let found = diagnostics("web/src/util/ajax/api/public/account.ts", "export function accountLogoutAjax() {}\n");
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
}
