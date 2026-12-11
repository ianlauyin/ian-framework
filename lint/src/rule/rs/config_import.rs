// `{name}` is used outside `config.rs`.
// Read the value in `config.rs` and pass the value to the caller.
// Why a lint rule: Only `config.rs` reads the settings of the app.

use std::path::{Path, PathBuf};

use syn::visit::Visit;
use syn::{Ident, Macro, Path as SynPath, UseTree, visit};

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::rs::macro_body::stmts;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "config-import",
    reason: Some("Only `config.rs` reads the settings of the app."),
};

const FRAMEWORK: &str = "ian_framework_rs";
const SECRETS: &[&str] = &["secret_manager", "SecretManager"];

pub fn diagnose(path: &Path, file: &RsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = Place::new(path, srcs);
    if place.is_file("config.rs") || place.is_file("log_config.rs") || place.in_folder("tests") {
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
        for stmt in &stmts(mac) {
            self.visit_stmt(stmt);
        }
    }
}

fn report_use<'a>(tree: &'a UseTree, prefix: &[&'a Ident], path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    let mut idents = prefix.to_vec();
    match tree {
        UseTree::Path(use_path) => {
            idents.push(&use_path.ident);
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
        UseTree::Glob(_) => report_path(&idents, path, diagnostics),
    }
}

fn report_path(idents: &[&Ident], path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    let Some((name, ident)) = restricted(idents) else {
        return;
    };
    let (line, column) = position(ident.span());
    diagnostics.push(Diagnostic::ian_lint(
        path,
        line,
        column,
        RULE,
        format!("`{name}` is used outside `config.rs`."),
        "Read the value in `config.rs` and pass the value to the caller.",
    ));
}

fn restricted<'a>(idents: &[&'a Ident]) -> Option<(String, &'a Ident)> {
    if let [first, second, ..] = idents
        && *first == FRAMEWORK
        && *second == "env"
    {
        return Some((format!("{FRAMEWORK}::env"), second));
    }
    idents
        .windows(2)
        .filter_map(|pair| if let [first, second] = pair { Some((first, second)) } else { None })
        .find(|(first, second)| **first == "gcp" && SECRETS.iter().any(|name| **second == name))
        .map(|(_, second)| (second.to_string(), *second))
}
