use std::path::{Path, PathBuf};

use crate::config::{Config, Ruleset, Side};
use crate::diagnostic::Diagnostic;
use crate::file::place::{is_frontend_source, is_rust_source, src_folders};
use crate::file_tree::FileTree;
use crate::rule::check::check_file;
use crate::rule::folder;
use crate::{Failure, Report, config};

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
    let (files, mut errors) = FileTree::walk(root);
    let (mut diagnostics, file_errors) = check_code_style(&files, &config, side);
    errors.extend(file_errors);
    diagnostics.sort();
    if root != Path::new(".") {
        for diagnostic in &mut diagnostics {
            diagnostic.path = root.join(&diagnostic.path);
        }
    }
    let mut report = Report {
        diagnostics,
        failures: Vec::new(),
    };
    if !errors.is_empty() {
        report.failures.push(Failure {
            output: errors.join("\n"),
        });
    }
    report
}

pub fn check_code_style(
    files: &FileTree,
    config: &Config,
    side: Side,
) -> (Vec<Diagnostic>, Vec<String>) {
    let fe = src_folders(&config.fe);
    let be = src_folders(&config.be);
    let mut diagnostics = Vec::new();
    if config.ruleset == Ruleset::Project {
        let all: Vec<PathBuf> = fe.iter().chain(&be).cloned().collect();
        let folder_rules = [
            (side.checks_fe(), &folder::PROJECT_FE_RULES[..], &fe),
            (side.checks_be(), &folder::PROJECT_BE_RULES[..], &be),
            (true, &folder::PROJECT_ALL_RULES[..], &all),
        ];
        for (checked, rules, srcs) in folder_rules {
            if checked {
                diagnostics.extend(rules.iter().flat_map(|diagnose| diagnose(files, srcs)));
            }
        }
    }
    let mut errors = Vec::new();
    for path in files.files() {
        let srcs = if side.checks_fe() && is_frontend_source(path, &fe) {
            &fe
        } else if side.checks_be() && is_rust_source(path, &be) {
            &be
        } else {
            continue;
        };
        match check_file(&files.root, path, srcs, config.ruleset) {
            Ok(checked) => diagnostics.extend(checked),
            Err(error) => errors.push(error),
        }
    }
    (diagnostics, errors)
}
