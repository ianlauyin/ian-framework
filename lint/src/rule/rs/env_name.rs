// An env value is read outside `env.rs`.
// Read the env value through `env.rs`.
// The env name `{name}` is not allowed.
// Let the caller pass the name.
// Use `GOOGLE_CLOUD_PROJECT` under `gcp`, or let the caller pass the name.
// Why a lint rule: The library does not choose an app env name.

use std::path::{Path, PathBuf};

use std::collections::{BTreeMap, BTreeSet};

use proc_macro2::Span;
use syn::spanned::Spanned as _;
use syn::visit::Visit;
use syn::{Expr, ExprCall, ExprLit, Ident, Item, Lit, Macro, UseTree, visit};

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::rs::macro_body::stmts;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "env-name",
    reason: "The library does not choose an app env name.",
};

const READS: &[&str] = &["var", "var_os", "vars", "vars_os"];
const HELPERS: &[&str] = &["optional", "required"];
const GOOGLE: &[&str] = &["GOOGLE_CLOUD_PROJECT"];
const FIX: &str = "Let the caller pass the name.";
const FRAMEWORK_FIX: &str =
    "Use `GOOGLE_CLOUD_PROJECT` under `gcp`, or let the caller pass the name.";

pub fn diagnose(path: &Path, file: &RsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    diagnose_file(path, file, srcs, false)
}

pub fn diagnose_framework(path: &Path, file: &RsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    diagnose_file(path, file, srcs, true)
}

fn diagnose_file(
    path: &Path,
    file: &RsFile,
    srcs: &[PathBuf],
    allow_google: bool,
) -> Vec<Diagnostic> {
    let place = Place::new(path, srcs);
    if place.in_folder("tests") {
        return Vec::new();
    }
    let mut pass = Pass {
        path,
        diagnostics: Vec::new(),
        place,
        allow_google,
        consts: const_values(&file.ast.items),
        reads: BTreeSet::new(),
        helpers: BTreeSet::new(),
        reported: BTreeSet::new(),
    };
    collect_uses(&file.ast.items, &mut pass.reads, &mut pass.helpers);
    pass.visit_file(&file.ast);
    pass.diagnostics
}

struct Pass<'a> {
    path: &'a Path,
    diagnostics: Vec<Diagnostic>,
    place: Place,
    allow_google: bool,
    consts: BTreeMap<String, (String, Span)>,
    reads: BTreeSet<String>,
    helpers: BTreeSet<String>,
    reported: BTreeSet<u32>,
}

impl Visit<'_> for Pass<'_> {
    fn visit_expr_call(&mut self, call: &ExprCall) {
        if let Expr::Path(path) = &*call.func {
            match kind(&path.path, &self.reads, &self.helpers) {
                Kind::Read => self.report_read(call.span()),
                Kind::Helper => self.report_name(call.args.first()),
                Kind::Other => {}
            }
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_macro(&mut self, mac: &Macro) {
        if mac.path.is_ident("env") || mac.path.is_ident("option_env") {
            self.report_read(mac.span());
        }
        visit::visit_macro(self, mac);
        for stmt in &stmts(mac) {
            self.visit_stmt(stmt);
        }
    }
}

enum Kind {
    Read,
    Helper,
    Other,
}

fn kind(path: &syn::Path, reads: &BTreeSet<String>, helpers: &BTreeSet<String>) -> Kind {
    let segments: Vec<_> = path
        .segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect();
    if segments.len() >= 2 {
        let function = segments[segments.len() - 1].as_str();
        let previous = segments[segments.len() - 2].as_str();
        if previous == "env" && READS.contains(&function) {
            return Kind::Read;
        }
        if previous == "env" && HELPERS.contains(&function) {
            return Kind::Helper;
        }
    }
    if segments.len() == 1 && path.leading_colon.is_none() {
        if reads.contains(&segments[0]) {
            return Kind::Read;
        }
        if helpers.contains(&segments[0]) {
            return Kind::Helper;
        }
    }
    Kind::Other
}

impl Pass<'_> {
    fn report_read(&mut self, span: Span) {
        if self.place.is_file("env.rs") {
            return;
        }
        self.report(
            span,
            "An env value is read outside `env.rs`.",
            "Read the env value through `env.rs`.",
        );
    }

    fn report_name(&mut self, arg: Option<&Expr>) {
        let Some(arg) = arg else {
            return;
        };
        let Some((name, span)) = literal(arg, &self.consts) else {
            return;
        };
        if self.allow_google && self.place.in_folder("gcp") && GOOGLE.contains(&name.as_str()) {
            return;
        }
        let fix = if self.allow_google {
            FRAMEWORK_FIX
        } else {
            FIX
        };
        self.report(span, format!("The env name `{name}` is not allowed."), fix);
    }

    fn report(&mut self, span: Span, problem: impl Into<String>, fix: impl Into<String>) {
        let offset = span.byte_range().start as u32;
        if !self.reported.insert(offset) {
            return;
        }
        let (line, column) = position(span);
        self.diagnostics
            .push(Diagnostic::new(self.path, line, column, RULE, problem, fix));
    }
}

fn literal(expr: &Expr, consts: &BTreeMap<String, (String, Span)>) -> Option<(String, Span)> {
    match expr {
        Expr::Lit(ExprLit {
            lit: Lit::Str(value),
            ..
        }) => Some((value.value(), value.span())),
        Expr::Path(path)
            if path.qself.is_none()
                && path.path.leading_colon.is_none()
                && path.path.segments.len() == 1 =>
        {
            let name = path.path.segments[0].ident.to_string();
            consts
                .get(&name)
                .map(|(value, span)| (value.clone(), *span))
        }
        _ => None,
    }
}

fn const_values(items: &[Item]) -> BTreeMap<String, (String, Span)> {
    let mut values = BTreeMap::new();
    collect_consts(items, &mut values);
    values
}

fn collect_consts(items: &[Item], values: &mut BTreeMap<String, (String, Span)>) {
    for item in items {
        match item {
            Item::Const(item) => insert_const(&item.ident, &item.expr, values),
            Item::Static(item) => insert_const(&item.ident, &item.expr, values),
            Item::Mod(item) => {
                if let Some((_, nested)) = &item.content {
                    collect_consts(nested, values);
                }
            }
            _ => {}
        }
    }
}

fn insert_const(ident: &Ident, expr: &Expr, values: &mut BTreeMap<String, (String, Span)>) {
    let Expr::Lit(ExprLit {
        lit: Lit::Str(value),
        ..
    }) = expr
    else {
        return;
    };
    values.insert(ident.to_string(), (value.value(), value.span()));
}

fn collect_uses(items: &[Item], reads: &mut BTreeSet<String>, helpers: &mut BTreeSet<String>) {
    for item in items {
        match item {
            Item::Use(item) => collect_tree(&item.tree, &[], reads, helpers),
            Item::Mod(item) => {
                if let Some((_, nested)) = &item.content {
                    collect_uses(nested, reads, helpers);
                }
            }
            _ => {}
        }
    }
}

fn collect_tree(
    tree: &UseTree,
    prefix: &[String],
    reads: &mut BTreeSet<String>,
    helpers: &mut BTreeSet<String>,
) {
    match tree {
        UseTree::Path(use_path) => {
            let mut next = prefix.to_vec();
            next.push(use_path.ident.to_string());
            collect_tree(&use_path.tree, &next, reads, helpers);
        }
        UseTree::Name(name) => bind(&name.ident, &name.ident, prefix, reads, helpers),
        UseTree::Rename(name) => bind(&name.ident, &name.rename, prefix, reads, helpers),
        UseTree::Glob(_) => {
            if is_std_env(prefix) {
                for name in READS {
                    reads.insert((*name).to_owned());
                }
            }
            if is_helper_env(prefix) {
                for name in HELPERS {
                    helpers.insert((*name).to_owned());
                }
            }
        }
        UseTree::Group(group) => {
            for item in &group.items {
                collect_tree(item, prefix, reads, helpers);
            }
        }
    }
}

fn bind(
    original: &Ident,
    local: &Ident,
    prefix: &[String],
    reads: &mut BTreeSet<String>,
    helpers: &mut BTreeSet<String>,
) {
    let name = original.to_string();
    if is_std_env(prefix) && READS.contains(&name.as_str()) {
        reads.insert(local.to_string());
    }
    if is_helper_env(prefix) && HELPERS.contains(&name.as_str()) {
        helpers.insert(local.to_string());
    }
}

fn is_std_env(prefix: &[String]) -> bool {
    prefix == ["std", "env"]
}

fn is_helper_env(prefix: &[String]) -> bool {
    prefix == ["env"] || prefix == ["crate", "env"] || prefix == ["self", "env"]
}
