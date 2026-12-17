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
/// The functions of `config` that `#[derive(Config)]` calls.
const CONFIG_READS: &[&str] = &["env", "secret"];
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
    if let [first, second, third, ..] = idents
        && *first == FRAMEWORK
        && *second == "config"
        && CONFIG_READS.iter().any(|name| **third == name)
    {
        return Some((format!("{FRAMEWORK}::config::{third}"), third));
    }
    idents
        .windows(2)
        .filter_map(|pair| if let [first, second] = pair { Some((first, second)) } else { None })
        .find(|(first, second)| **first == "gcp" && SECRETS.iter().any(|name| **second == name))
        .map(|(_, second)| (second.to_string(), *second))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::shared::rs::tests::with_source;
    use std::path::{Path, PathBuf};

    fn srcs() -> Vec<PathBuf> {
        vec![PathBuf::from("api/src")]
    }

    const SOURCE: &str = "\
use ian_framework_rs::env;
use ian_framework_rs::env::required as read;
use ian_framework_rs::env::*;
use ian_framework_rs::gcp::SecretManager;
use ian_framework_rs::gcp::secret_manager::SecretManager as Secrets;
use ian_framework_rs::{env, exception};
use ian_framework_rs::gcp::{SecretManager, PROJECT_ID_INVALID};

fn load() {
    let _ = ian_framework_rs::env::required(name());
    let _ = gcp::SecretManager::new();
}
";

    #[test]
    fn env_and_secret_in_config_rs_and_log_config_rs_pass() {
        for path in ["api/src/config.rs", "api/src/log_config.rs"] {
            assert!(with_source(Path::new(path), SOURCE, &srcs(), diagnose).is_empty());
        }
    }

    #[test]
    fn env_and_secret_in_a_test_file_pass() {
        for path in ["api/src/tests/app.rs", "api/tests/app.rs"] {
            assert!(with_source(Path::new(path), SOURCE, &srcs(), diagnose).is_empty());
        }
    }

    #[test]
    fn a_file_with_no_env_and_no_secret_passes() {
        let source = "\
use std::env;
use ian_framework_rs::exception::Exception;
use ian_framework_rs::gcp::PROJECT_ID_INVALID;
use ian_framework_rs::gcp::storage::Client;
use crate::config::Config;

fn sample(env: u8) -> u8 {
    let _ = \"ian_framework_rs::env::required\";
    let _ = env::temp_dir();
    env
}
";
        assert!(with_source(Path::new("api/src/app.rs"), source, &srcs(), diagnose).is_empty());
    }

    #[test]
    fn env_and_secret_outside_config_rs_fail() {
        for path in ["api/src/app.rs", "api/src/config/env.rs", "api/src/db/config.rs", "api/src/db/log_config.rs"] {
            let found = with_source(Path::new(path), SOURCE, &srcs(), diagnose);
            let lines: Vec<_> = found.iter().map(|item| item.line).collect();
            assert_eq!(lines, [1, 2, 3, 4, 5, 6, 7, 10, 11]);
            assert!(found.iter().all(|item| item.rule.id == "config-import"));
            assert_eq!(found[0].problem, "`ian_framework_rs::env` is used outside `config.rs`.");
            assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Read the value in `config.rs` and pass the value to the caller.");
            assert_eq!(found[3].problem, "`SecretManager` is used outside `config.rs`.");
            assert_eq!(found[4].problem, "`secret_manager` is used outside `config.rs`.");
            assert_eq!(found[7].problem, found[0].problem);
            assert_eq!(found[8].problem, found[3].problem);
            assert!(found.iter().all(|item| item.fix.as_deref().unwrap_or_default() == found[0].fix.as_deref().unwrap_or_default()));
        }
    }

    #[test]
    fn a_config_read_function_fails() {
        let source = "\
use ian_framework_rs::config::Config;
use ian_framework_rs::config::secret;

fn load(errors: &mut Vec<Exception>) -> Option<String> {
    ian_framework_rs::config::env(NAME, errors)
}
";
        let found = with_source(Path::new("api/src/app.rs"), source, &srcs(), diagnose);
        let problems: Vec<_> = found.iter().map(|item| (item.line, item.problem.as_str())).collect();
        assert_eq!(
            problems,
            [
                (2, "`ian_framework_rs::config::secret` is used outside `config.rs`."),
                (5, "`ian_framework_rs::config::env` is used outside `config.rs`."),
            ]
        );
    }

    #[test]
    fn env_and_secret_in_a_macro_call_fail() {
        let source = "\
fn load() {
    assert!(ian_framework_rs::env::required(name()).is_ok());
    let _ = vec![gcp::SecretManager::new()];
}
";
        let found = with_source(Path::new("api/src/app.rs"), source, &srcs(), diagnose);
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, [2, 3]);
    }
}
