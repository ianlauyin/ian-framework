use std::panic;
use std::path::{Path, PathBuf};
use std::thread;

use crate::config::{Config, Ruleset, Side};
use crate::diagnostic::Diagnostic;
use crate::file::File;
use crate::file::place::src_folders;
use crate::file_tree::FileTree;
use crate::rule::check::check_file;
use crate::rule::folder;
use crate::{Report, config, tool};

pub fn lint(root: &Path, side: Side) -> Result<Report, String> {
    let config = config::load(root)?;
    let files = FileTree::walk(root, &src_folders(&config.fe), &src_folders(&config.be))?;
    // Only the paths go to the Stylelint thread: a parsed Rust file cannot go to a different thread.
    let css: Vec<&Path> = files.files().filter(|(_, file)| matches!(file, File::Css { .. })).map(|(path, _)| path).collect();
    let tool_packages: &[PathBuf] = if side.checks_fe() { &config.fe } else { &[] };
    let mut report = thread::scope(|scope| {
        let biome = scope.spawn(|| tool::biome::run(root, tool_packages));
        let stylelint = scope.spawn(|| tool::stylelint::run(root, tool_packages, &css));
        let mut report = Report {
            diagnostics: check_code_style(&files, &config, side),
            failures: Vec::new(),
        };
        for handle in [biome, stylelint] {
            match handle.join().unwrap_or_else(|payload| panic::resume_unwind(payload)) {
                Ok(tool_diagnostics) => report.diagnostics.extend(tool_diagnostics),
                Err(failure) => report.failures.push(failure),
            }
        }
        report
    });
    if root != Path::new(".") {
        for diagnostic in &mut report.diagnostics {
            diagnostic.path = root.join(&diagnostic.path);
        }
    }
    Ok(report)
}

pub fn check_code_style(files: &FileTree, config: &Config, side: Side) -> Vec<Diagnostic> {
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
    for (path, file) in files.files() {
        let (checked, srcs) = match file {
            File::Css { .. } | File::Ts { .. } => (side.checks_fe(), &fe),
            File::Rs { .. } => (side.checks_be(), &be),
        };
        if checked {
            diagnostics.extend(check_file(path, file, srcs, config.ruleset));
        }
    }
    diagnostics
}
