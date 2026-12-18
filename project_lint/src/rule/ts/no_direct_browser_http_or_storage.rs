// `{name}` is used.
// Use `requestApiJson`, `uploadMultipartFile`, or `downloadFile` of `ian-framework-frontend`.
// Use `createJsonWebStorage` of `ian-framework-frontend`.
// Why a lint rule: The framework sends each request and reads the browser storage, so each call has the same errors, the same credentials, and typed keys.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::in_tests;
use crate::file::ts::ParsedTypeScriptFile;
use crate::file::ts::kind::TsNodeKind;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-direct-browser-http-or-storage",
    reason: Some("The framework sends each request and reads the browser storage, so each call has the same errors, the same credentials, and typed keys."),
};

const REQUEST_FIX: &str = "Use `requestApiJson`, `uploadMultipartFile`, or `downloadFile` of `ian-framework-frontend`.";
const STORAGE_FIX: &str = "Use `createJsonWebStorage` of `ian-framework-frontend`.";
/// A global name and its fix.
const GLOBALS: [(&str, &str); 4] = [("fetch", REQUEST_FIX), ("XMLHttpRequest", REQUEST_FIX), ("localStorage", STORAGE_FIX), ("sessionStorage", STORAGE_FIX)];
/// An object that has each global name as a property.
const GLOBAL_OBJECTS: [&str; 3] = ["window", "globalThis", "self"];
const BEACON: &str = "sendBeacon";

pub fn diagnose(path: &Path, file: &ParsedTypeScriptFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if in_tests(path, srcs) {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for node in &file.nodes {
        // The name of a type is also an identifier.
        let found = if let TsNodeKind::Identifier { name, declaration: None } = &node.kind {
            global(name).filter(|_| !node.parent.is_some_and(|parent| matches!(file.kind(parent), TsNodeKind::TypeReference { .. })))
        } else if let TsNodeKind::Member { object, property } = &node.kind {
            if property == BEACON {
                Some((BEACON, REQUEST_FIX))
            } else {
                global(property).filter(|_| is_global_object(file.kind(*object)))
            }
        } else {
            None
        };
        if let Some((name, fix)) = found {
            diagnostics.push(Diagnostic::ian_project_lint(path, node.line, node.column, RULE, format!("`{name}` is used."), fix));
        }
    }
    diagnostics
}

fn global(name: &str) -> Option<(&'static str, &'static str)> {
    GLOBALS.iter().find(|(global, _)| *global == name).copied()
}

fn is_global_object(kind: &TsNodeKind) -> bool {
    matches!(kind, TsNodeKind::Identifier { name, declaration: None } if GLOBAL_OBJECTS.contains(&name.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::ts::tests::with_srcs;

    fn problems(path: &str, source: &str) -> Vec<(u32, String)> {
        let found = with_srcs(Path::new(path), source, &[PathBuf::from("web/src")], diagnose);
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
            problems("web/src/page/login/controller.ts", SOURCE),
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
        assert!(problems("web/tests/util/a.test.ts", SOURCE).is_empty());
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
        assert!(problems("web/src/page/login/controller.ts", source).is_empty());
    }
}
