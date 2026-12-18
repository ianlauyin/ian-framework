// `std::env` is used.
// Read the value in `config.rs` with `ian_framework_backend::env` and pass the value to the caller.
// Why a lint rule: The app reads its settings only through the framework.

use std::path::{Path, PathBuf};

use syn::visit::Visit;
use syn::{Ident, Macro, Path as SynPath, UseTree, visit};

use crate::diagnostic::Diagnostic;
use crate::file::place::PackageRelativePath;
use crate::file::rs::macro_body::parse_macro_statements;
use crate::file::rs::{ParsedRustFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-direct-std-env-read",
    reason: Some("The app reads its settings only through the framework."),
};

pub fn diagnose(path: &Path, file: &ParsedRustFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    diagnose_file(path, file, srcs, false)
}

/// `env.rs` of the framework has the env helpers, so it reads `std::env`.
pub fn diagnose_framework(path: &Path, file: &ParsedRustFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    diagnose_file(path, file, srcs, true)
}

fn diagnose_file(path: &Path, file: &ParsedRustFile, srcs: &[PathBuf], allow_env_rs: bool) -> Vec<Diagnostic> {
    let place = PackageRelativePath::new(path, srcs);
    if place.in_folder("tests") || (allow_env_rs && place.is_file("env.rs")) {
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
    fn visit_path(&mut self, path: &SynPath) {
        let idents: Vec<_> = path.segments.iter().map(|segment| &segment.ident).collect();
        report_path(&idents, self.path, &mut self.diagnostics);
        visit::visit_path(self, path);
    }

    fn visit_use_tree(&mut self, tree: &UseTree) {
        report_use(tree, &[], self.path, &mut self.diagnostics);
    }

    fn visit_macro(&mut self, mac: &Macro) {
        visit::visit_macro(self, mac);
        for stmt in &parse_macro_statements(mac) {
            self.visit_stmt(stmt);
        }
    }
}

fn report_use<'a>(tree: &'a UseTree, prefix: &[&'a Ident], path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    let mut idents = prefix.to_vec();
    match tree {
        UseTree::Path(use_path) => {
            idents.push(&use_path.ident);
            if is_std_env(&idents) {
                report_path(&idents, path, diagnostics);
                return;
            }
            report_use(&use_path.tree, &idents, path, diagnostics);
        }
        UseTree::Group(group) => {
            for item in &group.items {
                report_use(item, prefix, path, diagnostics);
            }
        }
        UseTree::Name(name) => {
            idents.push(&name.ident);
            report_path(&idents, path, diagnostics);
        }
        UseTree::Rename(name) => {
            idents.push(&name.ident);
            report_path(&idents, path, diagnostics);
        }
        UseTree::Glob(_) => {}
    }
}

fn report_path(idents: &[&Ident], path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    let Some(env) = idents.get(1).filter(|_| is_std_env(idents)) else {
        return;
    };
    let (line, column) = position(env.span());
    diagnostics.push(Diagnostic::ian_project_lint(
        path,
        line,
        column,
        RULE,
        "`std::env` is used.",
        "Read the value in `config.rs` with `ian_framework_backend::env` and pass the value to the caller.",
    ));
}

fn is_std_env(idents: &[&Ident]) -> bool {
    matches!(idents, [first, second, ..] if *first == "std" && *second == "env")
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
use std::env;
use std::env::var;
use std::env::var as read;
use std::env::*;
use std::{env, fs};
use std::{env::{self, VarError}, fs};
use ::std::env::temp_dir;

fn load() {
    let _ = std::env::var(name());
    let _ = ::std::env::set_current_dir(root());
    let _: std::env::VarError = error();
}
";

    #[test]
    fn the_framework_form_permits_only_env_rs() {
        assert!(with_source(Path::new("api/src/env.rs"), SOURCE, &srcs(), diagnose_framework).is_empty());
        for path in ["api/src/config.rs", "api/src/gcp/env.rs"] {
            assert_eq!(with_source(Path::new(path), SOURCE, &srcs(), diagnose_framework).len(), 10, "{path}");
        }
    }

    #[test]
    fn std_env_in_a_project_file_fails() {
        for path in ["api/src/app.rs", "api/src/config.rs", "api/src/env.rs", "api/src/main.rs"] {
            let found = with_source(Path::new(path), SOURCE, &srcs(), diagnose);
            let lines: Vec<_> = found.iter().map(|item| item.line).collect();
            assert_eq!(lines, [1, 2, 3, 4, 5, 6, 7, 10, 11, 12]);
            assert!(found.iter().all(|item| item.rule.id == "no-direct-std-env-read"));
            assert!(found.iter().all(|item| item.problem == "`std::env` is used."));
            assert!(
                found
                    .iter()
                    .all(|item| item.fix.as_deref().unwrap_or_default() == "Read the value in `config.rs` with `ian_framework_backend::env` and pass the value to the caller.")
            );
        }
    }

    #[test]
    fn std_env_in_a_test_file_passes() {
        for path in ["api/src/tests/app.rs", "api/tests/app.rs"] {
            assert!(with_source(Path::new(path), SOURCE, &srcs(), diagnose).is_empty());
        }
    }

    #[test]
    fn a_file_with_no_std_env_passes() {
        let source = "\
use std::fs;
use std::path::Path;
use ian_framework_backend::env;
use crate::env::home;

fn sample(env: u8) -> u8 {
    let _ = \"std::env::var\";
    let _ = env::required(name());
    let _ = crate::env::home();
    let _ = other::std::env::var();
    env
}
";
        assert!(with_source(Path::new("api/src/app.rs"), source, &srcs(), diagnose).is_empty());
    }

    #[test]
    fn std_env_in_a_macro_call_fails() {
        let source = "\
fn load() {
    assert!(std::env::var(name()).is_ok());
    let _ = vec![std::env::temp_dir()];
}
";
        let found = with_source(Path::new("api/src/app.rs"), source, &srcs(), diagnose);
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, [2, 3]);
    }
}
