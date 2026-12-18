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
use crate::file::place::PackageRelativePath;
use crate::file::rs::macro_body::parse_macro_statements;
use crate::file::rs::{ParsedRustFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "framework-environment-access",
    reason: Some("The library does not choose an app env name."),
};

const READS: &[&str] = &["var", "var_os", "vars", "vars_os"];
const HELPERS: &[&str] = &["read_optional", "read_required"];
const GOOGLE: &[&str] = &["GOOGLE_CLOUD_PROJECT"];
const FIX: &str = "Let the caller pass the name.";
const FRAMEWORK_FIX: &str = "Use `GOOGLE_CLOUD_PROJECT` under `gcp`, or let the caller pass the name.";

pub fn diagnose(path: &Path, file: &ParsedRustFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    diagnose_file(path, file, srcs, false)
}

pub fn diagnose_framework(path: &Path, file: &ParsedRustFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    diagnose_file(path, file, srcs, true)
}

fn diagnose_file(path: &Path, file: &ParsedRustFile, srcs: &[PathBuf], allow_google: bool) -> Vec<Diagnostic> {
    let place = PackageRelativePath::new(path, srcs);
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
    place: PackageRelativePath,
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
        for stmt in &parse_macro_statements(mac) {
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
    let segments: Vec<_> = path.segments.iter().map(|segment| segment.ident.to_string()).collect();
    if let [.., previous, function] = segments.as_slice() {
        if previous == "env" && READS.contains(&function.as_str()) {
            return Kind::Read;
        }
        if previous == "env" && HELPERS.contains(&function.as_str()) {
            return Kind::Helper;
        }
    }
    if let [only] = segments.as_slice()
        && path.leading_colon.is_none()
    {
        if reads.contains(only) {
            return Kind::Read;
        }
        if helpers.contains(only) {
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
        self.report(span, "An env value is read outside `env.rs`.", "Read the env value through `env.rs`.");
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
        let fix = if self.allow_google { FRAMEWORK_FIX } else { FIX };
        self.report(span, format!("The env name `{name}` is not allowed."), fix);
    }

    fn report(&mut self, span: Span, problem: impl Into<String>, fix: impl Into<String>) {
        let offset = span.byte_range().start as u32;
        if !self.reported.insert(offset) {
            return;
        }
        let (line, column) = position(span);
        self.diagnostics.push(Diagnostic::ian_project_lint(self.path, line, column, RULE, problem, fix));
    }
}

fn literal(expr: &Expr, consts: &BTreeMap<String, (String, Span)>) -> Option<(String, Span)> {
    if let Expr::Lit(ExprLit { lit: Lit::Str(value), .. }) = expr {
        Some((value.value(), value.span()))
    } else if let Expr::Path(path) = expr
        && path.qself.is_none()
        && path.path.leading_colon.is_none()
        && path.path.segments.len() == 1
    {
        let name = path.path.segments.first()?.ident.to_string();
        consts.get(&name).map(|(value, span)| (value.clone(), *span))
    } else {
        None
    }
}

fn const_values(items: &[Item]) -> BTreeMap<String, (String, Span)> {
    let mut values = BTreeMap::new();
    collect_consts(items, &mut values);
    values
}

fn collect_consts(items: &[Item], values: &mut BTreeMap<String, (String, Span)>) {
    for item in items {
        if let Item::Const(constant) = item {
            insert_const(&constant.ident, &constant.expr, values);
        } else if let Item::Static(constant) = item {
            insert_const(&constant.ident, &constant.expr, values);
        } else if let Item::Mod(module) = item
            && let Some((_, nested)) = &module.content
        {
            collect_consts(nested, values);
        }
    }
}

fn insert_const(ident: &Ident, expr: &Expr, values: &mut BTreeMap<String, (String, Span)>) {
    let Expr::Lit(ExprLit { lit: Lit::Str(value), .. }) = expr else {
        return;
    };
    values.insert(ident.to_string(), (value.value(), value.span()));
}

fn collect_uses(items: &[Item], reads: &mut BTreeSet<String>, helpers: &mut BTreeSet<String>) {
    for item in items {
        if let Item::Use(import) = item {
            collect_tree(&import.tree, &[], reads, helpers);
        } else if let Item::Mod(module) = item
            && let Some((_, nested)) = &module.content
        {
            collect_uses(nested, reads, helpers);
        }
    }
}

fn collect_tree(tree: &UseTree, prefix: &[String], reads: &mut BTreeSet<String>, helpers: &mut BTreeSet<String>) {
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

fn bind(original: &Ident, local: &Ident, prefix: &[String], reads: &mut BTreeSet<String>, helpers: &mut BTreeSet<String>) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::rs::tests::with_source;
    use std::path::{Path, PathBuf};

    fn srcs() -> Vec<PathBuf> {
        vec![PathBuf::from("api/src")]
    }

    #[test]
    fn an_env_read_through_env_rs_passes() {
        let helper = "\
use std::env;

pub fn read_optional(name: &str) -> Result<String, AppError> {
    env::var(name)
}

pub fn read_required(name: &str) -> Result<String, AppError> {
    env::var(name)
}

const CODE: &str = \"APP_KEY\";
";
        assert!(with_source(Path::new("api/src/env.rs"), helper, &srcs(), diagnose).is_empty());
        let gcp = "\
const PROJECT_ENV: &str = \"GOOGLE_CLOUD_PROJECT\";

fn read() {
    let _ = env::read_optional(PROJECT_ENV);
    let _ = env::read_required(\"GOOGLE_CLOUD_PROJECT\");
}

fn temp() {
    let _ = std::env::temp_dir();
}

const CODE: &str = \"APP_KEY\";
";
        assert!(with_source(Path::new("api/src/gcp/project.rs"), gcp, &srcs(), diagnose_framework,).is_empty());
        let test = "\
fn read() {
    let _ = std::env::var(\"REDIS_URL\");
    let _ = env!(\"APP_KEY\");
}
";
        assert!(with_source(Path::new("api/src/tests/read.rs"), test, &srcs(), diagnose).is_empty());
    }

    #[test]
    fn an_env_name_outside_gcp_fails() {
        let source = "\
use std::env::var;

const APP_KEY: &str = \"APP_KEY\";

fn read() {
    let _ = std::env::var(\"OTHER\");
    let _ = env::read_optional(\"APP_PORT\");
    let _ = env::read_optional(APP_KEY);
    let _ = var(\"DIRECT\");
    let _ = env!(\"BUILT\");
}
";
        let found = with_source(Path::new("api/src/app.rs"), source, &srcs(), diagnose);
        assert_eq!(found.len(), 5);
        assert_eq!(found[0].rule.id, "framework-environment-access");
        assert_eq!(found[0].problem, "An env value is read outside `env.rs`.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Read the env value through `env.rs`.");
        assert_eq!(found[1].problem, "The env name `APP_PORT` is not allowed.");
        assert_eq!(found[1].fix.as_deref().unwrap_or_default(), "Let the caller pass the name.");
        assert_eq!(found[2].problem, "The env name `APP_KEY` is not allowed.");
        assert_eq!(found[3].problem, "An env value is read outside `env.rs`.");
        assert_eq!(found[4].problem, "An env value is read outside `env.rs`.");
        assert!(found.iter().all(|item| item.rule.id == "framework-environment-access"));
    }

    #[test]
    fn google_application_credentials_under_gcp_fails_in_the_framework() {
        let source = "\
const CREDENTIALS_ENV: &str = \"GOOGLE_APPLICATION_CREDENTIALS\";

fn read() {
    let _ = env::read_required(\"GOOGLE_APPLICATION_CREDENTIALS\");
    let _ = env::read_optional(CREDENTIALS_ENV);
}
";
        let found = with_source(Path::new("api/src/gcp/project.rs"), source, &srcs(), diagnose_framework);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].problem, "The env name `GOOGLE_APPLICATION_CREDENTIALS` is not allowed.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Use `GOOGLE_CLOUD_PROJECT` under `gcp`, or let the caller pass the name.");
        assert_eq!(found[1].problem, found[0].problem);
        assert_eq!(found[1].fix.as_deref().unwrap_or_default(), found[0].fix.as_deref().unwrap_or_default());
    }

    #[test]
    fn a_google_env_name_outside_gcp_fails_in_the_framework() {
        let source = "\
fn read() {
    let _ = env::read_optional(\"GOOGLE_CLOUD_PROJECT\");
}
";
        let found = with_source(Path::new("api/src/app.rs"), source, &srcs(), diagnose_framework);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].problem, "The env name `GOOGLE_CLOUD_PROJECT` is not allowed.");
    }

    #[test]
    fn a_google_env_name_under_gcp_fails_in_a_project() {
        let source = "\
fn read() {
    let _ = env::read_optional(\"GOOGLE_CLOUD_PROJECT\");
}
";
        let found = with_source(Path::new("api/src/gcp/project.rs"), source, &srcs(), diagnose);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].problem, "The env name `GOOGLE_CLOUD_PROJECT` is not allowed.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Let the caller pass the name.");
    }

    #[test]
    #[expect(clippy::literal_string_with_formatting_args, reason = "the source of the checked file")]
    fn an_env_read_in_a_macro_call_fails() {
        let source = "\
fn read() {
    let _ = format!(\"{:?}\", std::env::var(\"APP_KEY\"));
    assert!(env::read_required(\"APP_KEY\").is_ok());
    env!(\"APP_KEY\");
}
";
        let lines: Vec<_> = with_source(Path::new("api/src/work.rs"), source, &srcs(), diagnose).into_iter().map(|item| item.line).collect();
        assert_eq!(lines, vec![2, 3, 4]);
    }
}
