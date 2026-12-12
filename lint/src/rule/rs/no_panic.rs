// `{name}` can stop the process.
// Return an error.
// Why a lint rule: A panic in request-time code stops the server.

use std::path::{Path, PathBuf};

use syn::visit::Visit;
use syn::{ExprMethodCall, ImplItemConst, ItemConst, Macro, visit};

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::rs::macro_body::stmts;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-panic",
    reason: Some("A panic in request-time code stops the server."),
};

const METHODS: &[&str] = &["unwrap", "expect"];
const MACROS: &[&str] = &["panic", "unreachable", "todo"];

pub fn diagnose(path: &Path, file: &RsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    diagnose_file(path, file, srcs, true)
}

pub fn diagnose_framework(path: &Path, file: &RsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    diagnose_file(path, file, srcs, false)
}

fn diagnose_file(path: &Path, file: &RsFile, srcs: &[PathBuf], allow_main: bool) -> Vec<Diagnostic> {
    let place = Place::new(path, srcs);
    if place.in_folder("tests") || (allow_main && place.is_file("main.rs")) {
        return Vec::new();
    }
    let mut pass = Pass { path, diagnostics: Vec::new() };
    pass.visit_file(&file.ast);
    pass.diagnostics
}

struct Pass<'a> {
    path: &'a Path,
    diagnostics: Vec<Diagnostic>,
}

impl Visit<'_> for Pass<'_> {
    fn visit_item_const(&mut self, _item: &ItemConst) {}

    fn visit_impl_item_const(&mut self, _item: &ImplItemConst) {}

    fn visit_expr_method_call(&mut self, call: &ExprMethodCall) {
        if METHODS.iter().any(|name| call.method == name) {
            let (line, column) = position(call.method.span());
            self.diagnostics.push(Diagnostic::ian_lint(
                self.path,
                line,
                column,
                RULE,
                format!("`{}` can stop the process.", call.method),
                "Return an error.",
            ));
        }
        visit::visit_expr_method_call(self, call);
    }

    fn visit_macro(&mut self, mac: &Macro) {
        if let Some(last) = mac.path.segments.last()
            && MACROS.iter().any(|name| last.ident == name)
        {
            let (line, column) = position(last.ident.span());
            self.diagnostics.push(Diagnostic::ian_lint(
                self.path,
                line,
                column,
                RULE,
                format!("`{}!` can stop the process.", last.ident),
                "Return an error.",
            ));
        }
        visit::visit_macro(self, mac);
        for stmt in &stmts(mac) {
            self.visit_stmt(stmt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::rs::tests::with_source;
    use std::path::{Path, PathBuf};

    fn srcs() -> Vec<PathBuf> {
        vec![PathBuf::from("api/src")]
    }

    const SOURCE: &str = "\
fn run(value: Option<u8>) -> u8 {
    let first = value.unwrap();
    let second = value.expect(\"a value\");
    if first > second {
        panic!(\"order\");
    }
    match first {
        0 => unreachable!(),
        1 => todo!(),
        _ => vec![value.unwrap()][0],
    }
}
";

    #[test]
    fn a_panic_in_a_source_file_fails() {
        let found = with_source(Path::new("api/src/app.rs"), SOURCE, &srcs(), diagnose);
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, [2, 3, 5, 8, 9, 10]);
        assert_eq!(found[0].rule.id, "no-panic");
        assert_eq!(found[0].problem, "`unwrap` can stop the process.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Return an error.");
        assert_eq!(found[2].problem, "`panic!` can stop the process.");
    }

    #[test]
    fn a_panic_in_a_test_file_passes() {
        for path in ["api/src/tests.rs", "api/src/tests/app.rs", "api/tests/app.rs"] {
            assert!(with_source(Path::new(path), SOURCE, &srcs(), diagnose).is_empty());
            assert!(with_source(Path::new(path), SOURCE, &srcs(), diagnose_framework).is_empty());
        }
    }

    #[test]
    fn only_the_project_ruleset_allows_main() {
        let path = Path::new("api/src/main.rs");
        assert!(with_source(path, SOURCE, &srcs(), diagnose).is_empty());
        assert_eq!(with_source(path, SOURCE, &srcs(), diagnose_framework).len(), 6);
    }

    #[test]
    fn a_file_with_no_panic_passes() {
        let source = "\
fn run(value: Option<u8>) -> u8 {
    let _ = value.unwrap_or(0);
    let _ = value.unwrap_or_default();
    assert!(value.is_some());
    value.map_or(0, |value| value)
}
";
        assert!(with_source(Path::new("api/src/app.rs"), source, &srcs(), diagnose).is_empty());
    }

    #[test]
    fn a_panic_in_a_const_item_passes() {
        let source = "\
const LIMIT: u8 = match checked() {
    Some(limit) => limit,
    None => panic!(\"the limit is out of range\"),
};

struct App;

impl App {
    const SIZE: u8 = checked().unwrap();
}
";
        assert!(with_source(Path::new("api/src/app.rs"), source, &srcs(), diagnose).is_empty());
    }
}
