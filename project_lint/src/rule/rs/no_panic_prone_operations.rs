// `{name}` can stop the process.
// `{type}::{name}` can stop the process.
// Return an error.
// An index can stop the process.
// Use `get`, or a pattern.
// Why a lint rule: A panic in request-time code stops the server.

use std::path::{Path, PathBuf};

use syn::spanned::Spanned as _;
use syn::visit::Visit;
use syn::{Expr, ExprCall, ExprIndex, ExprMethodCall, ImplItemConst, ItemConst, Macro, visit};

use crate::diagnostic::Diagnostic;
use crate::file::place::PackageRelativePath;
use crate::file::rs::macro_body::parse_macro_statements;
use crate::file::rs::{ParsedRustFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-panic-prone-operations",
    reason: Some("A panic in request-time code stops the server."),
};

const METHODS: &[&str] = &["unwrap", "expect", "unwrap_err", "expect_err", "unwrap_unchecked"];
const MACROS: &[&str] = &["panic", "unreachable", "todo", "unimplemented", "assert", "assert_eq", "assert_ne"];
/// A function of `process` that stops the process.
const PROCESS_FUNCTIONS: &[&str] = &["exit", "abort"];

pub fn diagnose(path: &Path, file: &ParsedRustFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if PackageRelativePath::new(path, srcs).in_folder("tests") {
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

impl Pass<'_> {
    fn report(&mut self, span: proc_macro2::Span, name: &str) {
        let (line, column) = position(span);
        self.diagnostics.push(Diagnostic::ian_project_lint(
            self.path,
            line,
            column,
            RULE,
            format!("`{name}` can stop the process."),
            "Return an error.",
        ));
    }
}

impl Visit<'_> for Pass<'_> {
    fn visit_item_const(&mut self, _item: &ItemConst) {}

    fn visit_impl_item_const(&mut self, _item: &ImplItemConst) {}

    fn visit_expr_method_call(&mut self, call: &ExprMethodCall) {
        if METHODS.iter().any(|name| call.method == name) {
            self.report(call.method.span(), &call.method.to_string());
        }
        visit::visit_expr_method_call(self, call);
    }

    /// `Option::unwrap(value)` and `process::exit(1)`.
    fn visit_expr_call(&mut self, call: &ExprCall) {
        if let Expr::Path(function) = &*call.func
            && let Some(last) = function.path.segments.last()
            && let Some(before) = function.path.segments.iter().rev().nth(1)
        {
            let names = if before.ident == "process" { PROCESS_FUNCTIONS } else { METHODS };
            if names.iter().any(|name| last.ident == name) {
                self.report(last.ident.span(), &format!("{}::{}", before.ident, last.ident));
            }
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_expr_index(&mut self, index: &ExprIndex) {
        let (line, column) = position(index.index.span());
        self.diagnostics.push(Diagnostic::ian_project_lint(
            self.path,
            line,
            column,
            RULE,
            "An index can stop the process.",
            "Use `get`, or a pattern.",
        ));
        visit::visit_expr_index(self, index);
    }

    fn visit_macro(&mut self, mac: &Macro) {
        if let Some(last) = mac.path.segments.last()
            && MACROS.iter().any(|name| last.ident == name)
        {
            self.report(last.ident.span(), &format!("{}!", last.ident));
        }
        visit::visit_macro(self, mac);
        for stmt in &parse_macro_statements(mac) {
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
        assert_eq!(lines, [2, 3, 5, 8, 9, 10, 10]);
        assert_eq!(found[5].problem, "An index can stop the process.");
        assert_eq!(found[0].rule.id, "no-panic-prone-operations");
        assert_eq!(found[0].problem, "`unwrap` can stop the process.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Return an error.");
        assert_eq!(found[2].problem, "`panic!` can stop the process.");
    }

    #[test]
    fn a_panic_in_a_test_file_passes() {
        for path in ["api/src/tests.rs", "api/src/tests/app.rs", "api/tests/app.rs"] {
            assert!(with_source(Path::new(path), SOURCE, &srcs(), diagnose).is_empty());
        }
    }

    #[test]
    fn main_and_a_slice_and_unimplemented_fail() {
        assert_eq!(with_source(Path::new("api/src/main.rs"), SOURCE, &srcs(), diagnose).len(), 7);
        let source = "fn run(list: &[u8]) -> &[u8] {\n    if list.is_empty() {\n        unimplemented!();\n    }\n    &list[1..]\n}\n";
        let found = with_source(Path::new("api/src/app.rs"), source, &srcs(), diagnose);
        let problems: Vec<_> = found.iter().map(|item| (item.line, item.problem.as_str())).collect();
        assert_eq!(problems, [(3, "`unimplemented!` can stop the process."), (5, "An index can stop the process.")]);
    }

    #[test]
    fn a_file_with_no_panic_passes() {
        let source = "\
fn run(value: Option<u8>) -> u8 {
    let _ = value.unwrap_or(0);
    let _ = value.unwrap_or_default();
    debug_assert!(value.is_some());
    value.map_or(0, |value| value)
}
";
        assert!(with_source(Path::new("api/src/app.rs"), source, &srcs(), diagnose).is_empty());
    }

    #[test]
    fn an_assert_a_path_call_and_a_process_exit_fail() {
        let source = "\
fn run(value: Option<u8>, result: Result<u8, u8>) -> u8 {
    assert!(value.is_some());
    assert_eq!(value, Some(1));
    assert_ne!(value, None);
    let _ = result.unwrap_err();
    let _ = result.expect_err(\"an error\");
    let _ = unsafe { value.unwrap_unchecked() };
    let _ = Option::unwrap(value);
    if value.is_none() {
        std::process::exit(1);
    }
    process::abort()
}
";
        let found = with_source(Path::new("api/src/app.rs"), source, &srcs(), diagnose);
        let problems: Vec<_> = found.iter().map(|item| (item.line, item.problem.as_str())).collect();
        assert_eq!(
            problems,
            [
                (2, "`assert!` can stop the process."),
                (3, "`assert_eq!` can stop the process."),
                (4, "`assert_ne!` can stop the process."),
                (5, "`unwrap_err` can stop the process."),
                (6, "`expect_err` can stop the process."),
                (7, "`unwrap_unchecked` can stop the process."),
                (8, "`Option::unwrap` can stop the process."),
                (10, "`process::exit` can stop the process."),
                (12, "`process::abort` can stop the process."),
            ]
        );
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
