// A file outside `util/ajax/api` imports `{name}` from `ian-framework-fe`.
// Write the call in a service file below `util/ajax/api`, and call that function from a module.
// Why a lint rule: Each request to the API is in a service file, so the rules for the two sides can check its path and its types.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::{Place, in_tests};
use crate::file::ts::TsFile;
use crate::file::ts::kind::Kind;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "ajax-call-place",
    reason: Some("Each request to the API is in a service file, so the rules for the two sides can check its path and its types."),
};

const PACKAGE: &str = "ian-framework-fe";
const NAMES: [&str; 2] = ["ajax", "upload"];
const API: [&str; 3] = ["util", "ajax", "api"];

pub fn diagnose(path: &Path, file: &TsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if in_tests(path, srcs) || Place::new(path, srcs).parts().starts_with(&API) {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for node in &file.nodes {
        let Kind::ImportName { imported, is_type: false, .. } = &node.kind else {
            continue;
        };
        let from_package = node.parent.is_some_and(|parent| matches!(file.kind(parent), Kind::Import { from, is_type: false } if from == PACKAGE));
        if from_package && NAMES.contains(&imported.as_str()) {
            diagnostics.push(Diagnostic::ian_lint(
                path,
                node.line,
                node.column,
                RULE,
                format!("A file outside `util/ajax/api` imports `{imported}` from `{PACKAGE}`."),
                "Write the call in a service file below `util/ajax/api`, and call that function from a module.",
            ));
        }
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::shared::ts::tests::with_srcs;

    fn lines(path: &str, source: &str) -> Vec<u32> {
        let found = with_srcs(Path::new(path), source, &[PathBuf::from("web/src")], diagnose);
        found.iter().map(|item| item.line).collect()
    }

    const SOURCE: &str = "\
import {ajax} from \"ian-framework-fe\";
import {type ModuleState, upload as send} from \"ian-framework-fe\";
";

    #[test]
    fn a_service_file_and_a_test_file_can_import_ajax() {
        assert!(lines("web/src/util/ajax/api/account/login.ts", SOURCE).is_empty());
        assert!(lines("web/tests/util/ajax.test.ts", SOURCE).is_empty());
    }

    #[test]
    fn each_other_file_cannot_import_ajax_or_upload() {
        for path in [
            "web/src/module/clients/index.ts",
            "web/src/page/login/context.ts",
            "web/src/util/ajax/view/client.ts",
            "web/src/util/ajax.ts",
        ] {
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
        assert!(lines("web/src/module/clients/index.ts", source).is_empty());
    }
}
