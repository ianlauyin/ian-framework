use std::path::Path;

use crate::config::{Config, Side};
use crate::diagnostic::Diagnostic;
use crate::file_tree::{FileTree, src_folders};
use crate::rule::check::check_file;
use crate::{Failure, Report, config, file_tree, ruleset};

pub fn lint(root: &Path, side: Side) -> Report {
    let config = match config::load(root) {
        Ok(config) => config,
        Err(output) => {
            return Report {
                diagnostics: Vec::new(),
                failures: vec![Failure { output }],
            };
        }
    };
    let (files, walk_errors) = FileTree::walk(root);
    let mut failures = Vec::new();
    if !walk_errors.is_empty() {
        failures.push(Failure {
            output: walk_errors.join("\n"),
        });
    }
    let mut diagnostics = check_files(&files, &config, side, &mut failures);
    diagnostics.extend(check_folders(&files, &config, side));
    diagnostics.sort();
    if root != Path::new(".") {
        for diagnostic in &mut diagnostics {
            diagnostic.path = root.join(&diagnostic.path);
        }
    }
    Report {
        diagnostics,
        failures,
    }
}

fn check_files(
    files: &FileTree,
    config: &Config,
    side: Side,
    failures: &mut Vec<Failure>,
) -> Vec<Diagnostic> {
    let fe = src_folders(&config.fe);
    let be = src_folders(&config.be);
    let mut diagnostics = Vec::new();
    for path in files.files() {
        let result = if side.checks_fe() && file_tree::is_frontend_source(path, &fe) {
            check_file(&files.root, path, &fe, config.ruleset)
        } else if side.checks_be() && file_tree::is_rust_source(path, &be) {
            check_file(&files.root, path, &be, config.ruleset)
        } else {
            continue;
        };
        match result {
            Ok(found) => diagnostics.extend(found),
            Err(output) => failures.push(Failure { output }),
        }
    }
    diagnostics
}

fn check_folders(files: &FileTree, config: &Config, side: Side) -> Vec<Diagnostic> {
    let fe = src_folders(&config.fe);
    let be = src_folders(&config.be);
    let all: Vec<_> = fe.iter().chain(&be).cloned().collect();
    let mut diagnostics = Vec::new();
    for path in files.dirs() {
        for rule in ruleset::rules(config.ruleset).folder {
            let (checked, srcs) = match rule.side {
                Side::Fe => (side.checks_fe(), &fe),
                Side::Be => (side.checks_be(), &be),
                Side::All => (true, &all),
            };
            if checked && file_tree::in_src(path, srcs) {
                diagnostics.extend((rule.check)(path, files, srcs));
            }
        }
    }
    diagnostics
}
