// The error code in `exception!` is a string literal.
// Pass a constant for the error code.
// Why a lint rule: The error code is a constant.

use std::path::{Path, PathBuf};

use std::collections::BTreeSet;

use proc_macro2::{Span, TokenStream, TokenTree};
use syn::visit::Visit;
use syn::{Expr, ExprLit, Lit, Macro, visit};

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::rs::macro_body::stmts;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "exception-code",
    reason: "The error code is a constant.",
};

pub fn diagnose(path: &Path, file: &RsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if Place::new(path, srcs).in_folder("tests") {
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
    fn visit_macro(&mut self, mac: &Macro) {
        if is_exception(&mac.path) {
            self.scan(mac.tokens.clone());
        }
        visit::visit_macro(self, mac);
        for stmt in &stmts(mac) {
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
                if let TokenTree::Group(group) = &list[index + 2] {
                    self.scan(group.stream());
                }
                index += 3;
                continue;
            }
            if is_ident(list.get(index), "code")
                && is_punct(list.get(index + 1), '=')
                && let Some(span) = string_expr(&list[index + 2..])
            {
                self.report(span);
            }
            if let TokenTree::Group(group) = &list[index] {
                self.scan(group.stream());
            }
            index += 1;
        }
    }

    fn report(&mut self, span: Span) {
        let offset = span.byte_range().start as u32;
        if !self.reported.insert(offset) {
            return;
        }
        let (line, column) = position(span);
        self.diagnostics.push(Diagnostic::new(
            self.path,
            line,
            column,
            RULE,
            "The error code in `exception!` is a string literal.",
            "Pass a constant for the error code.",
        ));
    }
}

fn is_exception(path: &syn::Path) -> bool {
    path.segments
        .last()
        .is_some_and(|segment| segment.ident == "exception")
}

fn is_exception_group(list: &[TokenTree], index: usize) -> bool {
    is_ident(list.get(index), "exception")
        && is_punct(list.get(index + 1), '!')
        && matches!(list.get(index + 2), Some(TokenTree::Group(_)))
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
    match expr {
        Expr::Lit(ExprLit {
            lit: Lit::Str(value),
            ..
        }) => Some(value.span()),
        _ => None,
    }
}
