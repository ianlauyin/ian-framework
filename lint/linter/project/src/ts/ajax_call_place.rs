use std::path::Path;

use oxc_ast::AstKind;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::path::Place;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "ajax-call-place",
    reason: Some("Each request to the API is in a service file, so the rules for the two sides can check its path and its types."),
};

const PACKAGE: &str = "ian-framework-fe";
const NAMES: [&str; 2] = ["ajax", "upload"];
const API: [&str; 3] = ["util", "ajax", "api"];

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") || Place::new(path).parts().starts_with(&API) {
        return Vec::new();
    }
    let nodes = file.semantic.nodes();
    let mut diagnostics = Vec::new();
    for node in nodes.iter() {
        let AstKind::ImportSpecifier(name) = node.kind() else { continue };
        let AstKind::ImportDeclaration(import) = nodes.parent_kind(node.id()) else { continue };
        let imported = name.imported.name();
        let is_value = !name.import_kind.is_type() && !import.import_kind.is_type();
        if is_value && file.string(&import.source) == PACKAGE && NAMES.contains(&imported.as_str()) {
            let (line, column) = file.position(name.span.start);
            let problem = format!("A file outside `util/ajax/api` imports `{imported}` from `{PACKAGE}`.");
            let fix = "Write the call in a service file below `util/ajax/api`, and call that function from a module.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::diagnose;
    use crate::ts::tests::with_source;

    fn lines(path: &str, source: &str) -> Vec<u32> {
        let found = with_source(Path::new(path), source, diagnose);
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
        for path in ["src/module/clients/index.ts", "src/page/login/context.ts", "src/util/ajax/view/client.ts", "src/util/ajax.ts"] {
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
    fn the_error_is_at_the_name_and_a_file_outside_src_is_not_checked() {
        let found = with_source(Path::new("src/util/ajax.ts"), SOURCE, diagnose);
        assert_eq!((found[1].line, found[1].column), (2, 27));
        assert_eq!(found[1].problem, "A file outside `util/ajax/api` imports `upload` from `ian-framework-fe`.");
        assert!(lines("vite.config.ts", SOURCE).is_empty());
    }
}
