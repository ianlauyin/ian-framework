// A class or an interface in an ajax file uses `extends`.
// Write the members out in full.
// Why a lint rule: An ajax file shows the whole request and response in one place, and `extends` hides part of it.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::PackageRelativePath;
use crate::file::ts::ParsedTypeScriptFile;
use crate::file::ts::kind::TsNodeKind;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "api-types-no-inheritance",
    reason: Some("An ajax file shows the whole request and response in one place, and `extends` hides part of it."),
};

const FIX: &str = "Write the members out in full.";

pub fn diagnose(path: &Path, file: &ParsedTypeScriptFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = PackageRelativePath::new(path, srcs);
    if !matches!(&*place.parts(), ["api", _, ..]) {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for node in &file.nodes {
        if let TsNodeKind::Class { has_extends: true, .. } = &node.kind {
            diagnostics.push(Diagnostic::ian_project_lint(path, node.line, node.column, RULE, "A class uses `extends`.", FIX));
        } else if let TsNodeKind::TypeDeclaration { name, extends: Some(extends), .. } = &node.kind {
            diagnostics.push(Diagnostic::ian_project_lint(path, extends.0, extends.1, RULE, format!("The interface `{name}` uses `extends`."), FIX));
        }
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::Diagnostic;
    use crate::rule::ts::tests::with_srcs;
    use std::path::{Path, PathBuf};

    const PATH: &str = "web/src/api/services/account/logout.ts";

    fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
        with_srcs(Path::new(path), source, &[PathBuf::from("web/src")], diagnose)
    }

    #[test]
    fn an_ajax_file_without_extends_passes() {
        let source = "export interface AccountLogoutRequest {\n    code: string;\n}\n";
        assert!(diagnostics(PATH, source).is_empty());
    }

    #[test]
    fn an_interface_that_extends_fails() {
        let source = "export interface AccountLogoutRequest extends Base {}\n";
        assert_eq!(diagnostics(PATH, source).len(), 1);
    }

    #[test]
    fn a_class_that_extends_fails() {
        let source = "class Foo extends Bar {}\n";
        assert_eq!(diagnostics(PATH, source).len(), 1);
    }

    #[test]
    fn a_file_outside_the_ajax_folder_passes() {
        let source = "export interface Foo extends Base {}\n";
        assert!(diagnostics("web/src/util/format.ts", source).is_empty());
    }
}
