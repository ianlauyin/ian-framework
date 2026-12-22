use std::path::Path;

use oxc_ast::AstKind;
use oxc_ast::ast::{Expression, ImportDeclarationSpecifier, StringLiteral};

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::path::Place;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "ajax-import",
    reason: Some("Only a module calls the API, so the data of the API has one owner."),
};

const API: [&str; 3] = ["util", "ajax", "api"];

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let place = Place::new(path);
    let parts = place.parts();
    if !path.starts_with("src") || matches!(parts.as_slice(), ["module", _, "index.ts"]) {
        return Vec::new();
    }
    let Some((_, folders)) = parts.split_last() else { return Vec::new() };
    let mut diagnostics = Vec::new();
    for node in file.semantic.nodes().iter() {
        let Some(literal) = value_source(node.kind()) else { continue };
        let text = file.string(literal);
        if target(folders, text).is_some_and(|target| target.starts_with(&API)) {
            let (line, column) = file.position(literal.span.start);
            let problem = format!("`{text}` imports a value of a service file outside the `index.ts` of a module.");
            let fix = "Call the ajax function in a module, and call the module from the page. Import only a type with `import type`.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    }
    diagnostics
}

/// The path of an import or of an export with `from` that gives a value, and the path of an `import("./x")`.
/// `import type {A}` and `import {type A, type B}` give no value.
fn value_source(kind: AstKind<'static>) -> Option<&'static StringLiteral<'static>> {
    if let AstKind::ImportDeclaration(import) = kind {
        let is_type_name = |name: &ImportDeclarationSpecifier| matches!(name, ImportDeclarationSpecifier::ImportSpecifier(name) if name.import_kind.is_type());
        let only_type_names = import.specifiers.as_ref().is_some_and(|names| !names.is_empty() && names.iter().all(is_type_name));
        let only_types = import.import_kind.is_type() || only_type_names;
        (!only_types).then_some(&import.source)
    } else if let AstKind::ExportFromDeclaration(export) = kind {
        let names = &export.specifiers;
        let only_types = export.export_kind.is_type() || (!names.is_empty() && names.iter().all(|name| name.export_kind.is_type()));
        (!only_types).then_some(&export.source)
    } else if let AstKind::ExportAllDeclaration(export) = kind {
        (!export.export_kind.is_type()).then_some(&export.source)
    } else if let AstKind::ImportExpression(import) = kind
        && let Expression::StringLiteral(literal) = &import.source
    {
        Some(literal)
    } else {
        None
    }
}

/// The parts of the path that the specifier gives. A relative path starts at `folders`, the folder of the file.
/// `None` for a relative path that goes out of the src folder.
fn target<'a>(folders: &[&'a str], specifier: &'a str) -> Option<Vec<&'a str>> {
    let is_relative = specifier == "." || specifier == ".." || specifier.starts_with("./") || specifier.starts_with("../");
    if !is_relative {
        return Some(specifier.split('/').collect());
    }
    let mut target = folders.to_vec();
    for part in specifier.split('/') {
        match part {
            "." | "" => {}
            ".." => {
                target.pop()?;
            }
            _ => target.push(part),
        }
    }
    Some(target)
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
            let found = with_source(Path::new(path), VALUES, diagnose);
            let lines: Vec<_> = found.iter().map(|item| item.line).collect();
            assert_eq!(lines, [1, 2, 3, 4, 5, 6, 7], "{path}");
            assert_eq!(found[0].rule.id, "ajax-import");
            assert_eq!(found[0].problem, "`util/ajax/api/client` imports a value of a service file outside the `index.ts` of a module.");
        }
    }

    #[test]
    fn the_error_is_at_the_path_and_a_file_outside_src_is_not_checked() {
        let found = with_source(Path::new("src/page/login/context.ts"), VALUES, diagnose);
        let columns: Vec<_> = found.iter().map(|item| item.column).collect();
        assert_eq!(columns, [30, 52, 25, 32, 15, 21, 8]);
        assert!(lines("vite.config.ts", VALUES).is_empty());
    }
}
