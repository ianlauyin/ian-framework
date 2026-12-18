use std::panic;
use std::path::{Path, PathBuf};
use std::thread;

use crate::config::{CheckScope, LintConfig};
use crate::diagnostic::Diagnostic;
use crate::file::ParsedSourceFile;
use crate::file::place::src_folders;
use crate::file_tree::SourceFileIndex;
use crate::rule::check::check_file;
use crate::rule::cross_file;
use crate::{LintReport, config, external_linter};

pub fn run_checks(root: &Path, side: CheckScope) -> Result<LintReport, String> {
    let config = config::load_config(root)?;
    let files = SourceFileIndex::scan_and_parse(root, &src_folders(&config.frontend), &src_folders(&config.backend))?;
    // Only the paths go to the Stylelint thread: a parsed Rust file cannot go to a different thread.
    let css: Vec<&Path> = files.files().filter(|(_, file)| matches!(file, ParsedSourceFile::Css { .. })).map(|(path, _)| path).collect();
    let tool_packages: &[PathBuf] = if side.checks_fe() { &config.frontend } else { &[] };
    let mut report = thread::scope(|scope| {
        let biome = scope.spawn(|| external_linter::biome::run(root, tool_packages));
        let stylelint = scope.spawn(|| external_linter::stylelint::run(root, tool_packages, &css));
        let mut report = LintReport {
            diagnostics: run_builtin_rules(&files, &config, side),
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

pub fn run_builtin_rules(files: &SourceFileIndex, config: &LintConfig, side: CheckScope) -> Vec<Diagnostic> {
    let frontend = src_folders(&config.frontend);
    let backend = src_folders(&config.backend);
    let mut diagnostics = Vec::new();
    let all: Vec<PathBuf> = frontend.iter().chain(&backend).cloned().collect();
    let folder_rules = [
        (side.checks_fe(), &cross_file::FRONTEND_RULES[..], &frontend),
        (side.checks_be(), &cross_file::BACKEND_RULES[..], &backend),
        (true, &cross_file::CROSS_STACK_RULES[..], &all),
    ];
    for (checked, rules, srcs) in folder_rules {
        if checked {
            diagnostics.extend(rules.iter().flat_map(|diagnose| diagnose(files, srcs)));
        }
    }
    for (path, file) in files.files() {
        let (checked, srcs) = match file {
            ParsedSourceFile::Css { .. } | ParsedSourceFile::Ts { .. } => (side.checks_fe(), &frontend),
            ParsedSourceFile::Rs { .. } => (side.checks_be(), &backend),
        };
        if checked {
            diagnostics.extend(check_file(path, file, srcs, config.ruleset));
        }
    }
    diagnostics
}
