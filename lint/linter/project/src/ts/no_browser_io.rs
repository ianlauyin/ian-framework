use std::path::Path;

use oxc_ast::AstKind;
use oxc_ast::ast::Expression;
use oxc_span::GetSpan as _;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-browser-io",
    reason: Some("The framework sends each request and reads the browser storage, so each call has the same errors, the same credentials, and typed keys."),
};

const REQUEST_FIX: &str = "Use `ajax`, `upload`, or `downloadFile` of `ian-framework-fe`.";
const STORAGE_FIX: &str = "Use `createStorage` of `ian-framework-fe`.";
/// A global name and its fix.
const GLOBALS: [(&str, &str); 4] = [("fetch", REQUEST_FIX), ("XMLHttpRequest", REQUEST_FIX), ("localStorage", STORAGE_FIX), ("sessionStorage", STORAGE_FIX)];
/// An object that has each global name as a property.
const GLOBAL_OBJECTS: [&str; 3] = ["window", "globalThis", "self"];
const BEACON: &str = "sendBeacon";

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let nodes = file.semantic.nodes();
    let mut diagnostics = Vec::new();
    for node in nodes.iter() {
        let found = if let AstKind::IdentifierReference(reference) = node.kind() {
            // The name of a type is also a reference.
            let is_type = matches!(nodes.parent_kind(node.id()), AstKind::TSTypeReference(_));
            global(&reference.name).filter(|_| !is_type && file.symbol(reference).is_none())
        } else if let AstKind::StaticMemberExpression(member) = node.kind() {
            if member.property.name == BEACON {
                Some((BEACON, REQUEST_FIX))
            } else {
                let on_global_object = matches!(&member.object, Expression::Identifier(object) if GLOBAL_OBJECTS.contains(&object.name.as_str()) && file.symbol(object).is_none());
                global(&member.property.name).filter(|_| on_global_object)
            }
        } else {
            None
        };
        if let Some((name, fix)) = found {
            let (line, column) = file.position(node.kind().span().start);
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, format!("`{name}` is used."), fix));
        }
    }
    diagnostics
}

fn global(name: &str) -> Option<(&'static str, &'static str)> {
    GLOBALS.iter().find(|(global, _)| *global == name).copied()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::diagnose;

    use crate::ts::tests::with_source;

    fn problems(path: &str, source: &str) -> Vec<(u32, String)> {
        let found = with_source(Path::new(path), source, diagnose);
        found.into_iter().map(|item| (item.line, item.problem)).collect()
    }

    const SOURCE: &str = "\
const response = await fetch(\"/api/a\");
const request = new XMLHttpRequest();
navigator.sendBeacon(\"/log\", body);
localStorage.setItem(\"a\", \"b\");
const text = window.sessionStorage.getItem(\"a\");
const send = globalThis.fetch;
";

    #[test]
    fn a_request_and_a_storage_read_fail() {
        assert_eq!(
            problems("src/page/login/context.ts", SOURCE),
            [
                (1, "`fetch` is used.".to_owned()),
                (2, "`XMLHttpRequest` is used.".to_owned()),
                (3, "`sendBeacon` is used.".to_owned()),
                (4, "`localStorage` is used.".to_owned()),
                (5, "`sessionStorage` is used.".to_owned()),
                (6, "`fetch` is used.".to_owned()),
            ]
        );
    }

    #[test]
    fn a_test_file_is_not_checked() {
        assert!(problems("tests/util/a.test.ts", SOURCE).is_empty());
    }

    #[test]
    fn a_name_that_the_file_declares_and_a_property_of_a_different_object_pass() {
        let source = "\
import {fetch} from \"util/request\";
function load(localStorage: Map<string, string>): void {
    fetch(localStorage.get(\"a\"));
    client.fetch();
    const type: XMLHttpRequest | null = null;
    const key = \"fetch\";
}
";
        assert!(problems("src/page/login/context.ts", source).is_empty());
    }

    #[test]
    fn the_error_has_the_position_of_the_name_and_the_fix_of_the_name() {
        let found = with_source(Path::new("src/page/login/context.ts"), SOURCE, diagnose);
        let columns: Vec<_> = found.iter().map(|item| item.column).collect();
        assert_eq!(columns, [24, 21, 1, 1, 14, 14]);
        assert_eq!(found[0].fix.as_deref(), Some("Use `ajax`, `upload`, or `downloadFile` of `ian-framework-fe`."));
        assert_eq!(found[3].fix.as_deref(), Some("Use `createStorage` of `ian-framework-fe`."));
        assert!(problems("vite.config.ts", SOURCE).is_empty());
    }
}
