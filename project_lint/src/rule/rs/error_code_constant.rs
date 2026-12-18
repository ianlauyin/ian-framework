// The error code in `app_error!` is a string literal.
// The error code in `with_code` is a string literal.
// Pass a constant for the error code.
// Why a lint rule: The error code is a constant.

use std::path::{Path, PathBuf};

use std::collections::BTreeSet;

use proc_macro2::{Span, TokenStream, TokenTree};
use syn::visit::Visit;
use syn::{Expr, ExprLit, ExprMethodCall, Lit, Macro, visit};

use crate::diagnostic::Diagnostic;
use crate::file::place::PackageRelativePath;
use crate::file::rs::macro_body::parse_macro_statements;
use crate::file::rs::{ParsedRustFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "error-code-constant",
    reason: Some("The error code is a constant."),
};

pub fn diagnose(path: &Path, file: &ParsedRustFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if PackageRelativePath::new(path, srcs).in_folder("tests") {
        return Vec::new();
    }
    let mut pass = Pass {
        path,
        diagnostics: Vec::new(),
        reported: BTreeSet::new(),
    };
    pass.visit_file(&file.ast);
    pass.diagnostics
}

struct Pass<'a> {
    path: &'a Path,
    diagnostics: Vec<Diagnostic>,
    reported: BTreeSet<u32>,
}

impl Visit<'_> for Pass<'_> {
    fn visit_expr_method_call(&mut self, call: &ExprMethodCall) {
        if call.method == "with_code"
            && let Some(Expr::Lit(ExprLit { lit: Lit::Str(value), .. })) = call.args.first()
        {
            self.report(value.span(), "with_code");
        }
        visit::visit_expr_method_call(self, call);
    }

    fn visit_macro(&mut self, mac: &Macro) {
        if is_exception(&mac.path) {
            self.scan(mac.tokens.clone());
        }
        visit::visit_macro(self, mac);
        for stmt in &parse_macro_statements(mac) {
            self.visit_stmt(stmt);
        }
    }
}

impl Pass<'_> {
    fn scan(&mut self, tokens: TokenStream) {
        let list: Vec<_> = tokens.into_iter().collect();
        let mut index = 0;
        while index < list.len() {
            if is_exception_group(&list, index) {
                if let Some(TokenTree::Group(group)) = list.get(index + 2) {
                    self.scan(group.stream());
                }
                index += 3;
                continue;
            }
            if is_ident(list.get(index), "code")
                && is_punct(list.get(index + 1), '=')
                && let Some(span) = string_expr(list.get(index + 2..).unwrap_or_default())
            {
                self.report(span, "app_error!");
            }
            if let Some(TokenTree::Group(group)) = list.get(index) {
                self.scan(group.stream());
            }
            index += 1;
        }
    }

    fn report(&mut self, span: Span, place: &str) {
        let offset = span.byte_range().start as u32;
        if !self.reported.insert(offset) {
            return;
        }
        let (line, column) = position(span);
        self.diagnostics.push(Diagnostic::ian_project_lint(
            self.path,
            line,
            column,
            RULE,
            format!("The error code in `{place}` is a string literal."),
            "Pass a constant for the error code.",
        ));
    }
}

fn is_exception(path: &syn::Path) -> bool {
    path.segments.last().is_some_and(|segment| segment.ident == "app_error")
}

fn is_exception_group(list: &[TokenTree], index: usize) -> bool {
    is_ident(list.get(index), "app_error") && is_punct(list.get(index + 1), '!') && matches!(list.get(index + 2), Some(TokenTree::Group(_)))
}

fn is_ident(tree: Option<&TokenTree>, name: &str) -> bool {
    matches!(tree, Some(TokenTree::Ident(ident)) if ident == name)
}

fn is_punct(tree: Option<&TokenTree>, ch: char) -> bool {
    matches!(tree, Some(TokenTree::Punct(punct)) if punct.as_char() == ch)
}

fn string_expr(tokens: &[TokenTree]) -> Option<Span> {
    let mut expr_tokens = Vec::new();
    for tree in tokens {
        if matches!(tree, TokenTree::Punct(punct) if punct.as_char() == ',') {
            break;
        }
        expr_tokens.push(tree.clone());
    }
    let expr = syn::parse2::<Expr>(TokenStream::from_iter(expr_tokens)).ok()?;
    if let Expr::Lit(ExprLit { lit: Lit::Str(value), .. }) = expr { Some(value.span()) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::rs::tests::with_source;
    use std::path::{Path, PathBuf};

    #[test]
    fn a_constant_error_code_passes() {
        let source = "\
fn build(err: Error) {
    let _ = app_error!(code = CODE, \"message\");
    let _ = app_error!(severity = Severity::Warn, code = CODE, \"message\", source = err);
    let _ = app_error!(code = error_response(&err), \"message\");
    let _ = app_error!(code = CODE, \"message\", source = app_error!(code = OTHER, \"inner\"));
}
";
        assert!(with_source(Path::new("api/src/app.rs"), source, &[], diagnose).is_empty());
    }

    #[test]
    fn a_string_literal_error_code_in_a_test_file_passes() {
        let source = "\
fn build() {
    let _ = app_error!(code = \"CODE\", \"message\");
}
";
        let srcs = [PathBuf::from("api/src")];
        assert!(with_source(Path::new("api/src/tests/app.rs"), source, &srcs, diagnose).is_empty());
        assert!(with_source(Path::new("api/tests/app.rs"), source, &srcs, diagnose).is_empty());
    }

    #[test]
    fn a_string_literal_error_code_fails() {
        let source = "\
fn build() {
    let _ = app_error!(code = \"CODE\", \"message\");
    let _ = app_error!(
        severity = Severity::Warn,
        code = \"CODE\",
        \"message\",
    );
    let _ = app_error!(code = CODE, \"message\", source = app_error!(code = \"INNER\", \"inner\"));
}
";
        let found = with_source(Path::new("api/src/app.rs"), source, &[], diagnose);
        assert_eq!(found.len(), 3);
        assert_eq!(found[0].line, 2);
        assert_eq!(found[0].rule.id, "error-code-constant");
        assert_eq!(found[0].problem, "The error code in `app_error!` is a string literal.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Pass a constant for the error code.");
        assert_eq!(found[1].line, 5);
        assert_eq!(found[2].line, 8);
        assert!(found.iter().all(|item| item.problem == found[0].problem));
        assert!(found.iter().all(|item| item.fix.as_deref().unwrap_or_default() == found[0].fix.as_deref().unwrap_or_default()));
    }

    #[test]
    fn a_string_literal_in_with_code_fails() {
        let source = "\
fn build(error: AppError) -> AppError {
    let error = error.with_code(CODE);
    error.with_code(\"CODE\")
}
";
        let found = with_source(Path::new("api/src/app.rs"), source, &[], diagnose);
        let problems: Vec<_> = found.iter().map(|item| (item.line, item.problem.as_str())).collect();
        assert_eq!(problems, [(3, "The error code in `with_code` is a string literal.")]);
    }

    #[test]
    fn a_string_literal_error_code_in_another_macro_call_fails() {
        let source = "\
fn build() {
    let _ = vec![app_error!(code = \"CODE\", \"message\")];
    app_error!(code = \"CODE\", \"message\");
}
";
        let lines: Vec<_> = with_source(Path::new("api/src/app.rs"), source, &[], diagnose).into_iter().map(|item| item.line).collect();
        assert_eq!(lines, vec![2, 3]);
    }
}
