pub mod lint_ignore;
pub mod rule;

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::{IsTerminal as _, stderr, stdout};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc;
use std::thread;

use crate::color::{GREEN, RED, paint};
use crate::diagnostic::Diagnostic;
use crate::file::File;
use crate::file_tree::FileTree;
use crate::lint::rule::Rules;
use crate::tool;
use crate::tool::LinterResult;

/// The rules of a linter. It gets the root, as an absolute path, and the files below the root.
pub type Check = fn(&Path, FileTree) -> LinterResult;

/// The program of a linter.
///
/// Usage: `<linter> [root]`. The root is a package folder or a crate folder. The default root is the current folder.
/// Exit code: 0 for no errors, 1 for lint errors, 2 when a linter did not run correctly or this program cannot read or parse a file.
/// The output is text, not JSON: its reader is an AI agent, and text costs fewer tokens.
#[allow(clippy::print_stdout, clippy::print_stderr, reason = "This program writes the lint report to the terminal.")]
pub fn main(check: Check) -> ExitCode {
    let root = env::args_os().nth(1).map_or_else(|| PathBuf::from("."), PathBuf::from);
    let out_color = stdout().is_terminal();
    let err_color = stderr().is_terminal();

    let diagnostics = match lint(&root, check) {
        Ok(diagnostics) => diagnostics,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(2);
        }
    };
    for diagnostic in &diagnostics {
        println!("{}", diagnostic.render(out_color));
    }
    let mut reason_by_rule = BTreeMap::new();
    for diagnostic in &diagnostics {
        if let Some(reason) = diagnostic.rule.reason {
            reason_by_rule.insert(diagnostic.rule.id, (diagnostic.linter, reason));
        }
    }
    if !reason_by_rule.is_empty() {
        println!("\n{}", paint("why each rule exists:", out_color.then_some(GREEN)));
    }
    for (id, (linter, reason)) in reason_by_rule {
        println!("{} {reason}", paint(&format!("{linter}/{id}:"), out_color.then_some(RED)));
    }
    if diagnostics.is_empty() {
        return ExitCode::SUCCESS;
    }
    eprintln!("{}", paint("lint failed. Correct each error, then run the command again.", err_color.then_some(RED)));
    ExitCode::FAILURE
}

/// Biome and Stylelint run only when the root is a frontend package: a folder with a `package.json`.
///
/// Returns at the first linter error and does not wait for the other linter: its child process continues to its end.
#[expect(clippy::unwrap_in_result, reason = "A linter thread panics only on a bug in this program.")]
pub fn lint(root: &Path, check: Check) -> LinterResult {
    let root = fs::canonicalize(root).map_err(|error| format!("{}: {error}", root.display()))?;
    let files = FileTree::walk(&root, &root)?;
    let is_frontend = root.join("package.json").is_file();

    let (sender, results) = mpsc::channel();
    thread::spawn({
        let sender = sender.clone();
        let root = root.clone();
        move || sender.send(if is_frontend { tool::biome::run(&root) } else { Ok(Vec::new()) })
    });
    thread::spawn({
        let has_css = is_frontend && tool::stylelint::has_input(&files);
        let root = root.clone();
        move || sender.send(if has_css { tool::stylelint::run(&root) } else { Ok(Vec::new()) })
    });

    let mut diagnostics = check(&root, files)?;
    diagnostics.extend(results.recv().expect("a linter thread panicked")?);
    diagnostics.extend(results.recv().expect("a linter thread panicked")?);
    diagnostics.sort_by_key(|diagnostic| diagnostic.linter);
    Ok(diagnostics)
}

/// Runs the folder rules on the tree, and the rules of each file on that file. A file with a path that starts with
/// `..` is not in the package of the root, so the file rules do not check it.
pub fn check_code_style(files: &FileTree, rules: &Rules) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for diagnose in rules.folder {
        diagnostics.extend(diagnose(files));
    }
    for (path, file) in files.files() {
        match file {
            File::Image { bytes } => {
                for diagnose in rules.asset {
                    diagnostics.extend(diagnose(path, *bytes));
                }
            }
            File::Css { source, css } => {
                let mut found = Vec::new();
                for diagnose in rules.css {
                    found.extend(diagnose(path, css));
                }
                diagnostics.extend(lint_ignore::filter_diagnostics(found, source));
            }
            File::Rs { source, rs } => {
                let mut found = Vec::new();
                for diagnose in rules.rs {
                    found.extend(diagnose(path, rs));
                }
                diagnostics.extend(lint_ignore::filter_diagnostics(found, source));
            }
            File::Ts { ts } => {
                let mut found = Vec::new();
                for diagnose in rules.ts {
                    found.extend(diagnose(path, ts));
                }
                diagnostics.extend(lint_ignore::filter_diagnostics(found, ts.semantic.source_text()));
            }
            File::Other => {}
        }
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{check_code_style, lint};
    use crate::diagnostic::Diagnostic;
    use crate::file::File;
    use crate::file::css::CssFile;
    use crate::file::rs::RsFile;
    use crate::file::ts::TsFile;
    use crate::file_tree::FileTree;
    use crate::lint::rule::{Rule, Rules};

    fn report(path: &Path, id: &'static str) -> Vec<Diagnostic> {
        vec![Diagnostic::ian_lint(path, 1, 1, Rule { id, reason: None }, "problem", "fix")]
    }

    const RULES: Rules = Rules {
        folder: &[|files| report(Path::new(""), if files.has_dir(Path::new("src")) { "folder" } else { "no-src" })],
        asset: &[|path, _| report(path, "asset")],
        css: &[|path, _| report(path, "css")],
        rs: &[|path, _| report(path, "rs"), |path, _| report(path, "rs-two")],
        ts: &[|path, _| report(path, "ts")],
    };

    #[test]
    fn code_style_check_runs_the_folder_rules_and_the_rules_of_each_file() {
        let css_source = ".a {} /* ian-lint-ignore --rule css: the reason */";
        let rs_source = "fn a() {} // ian-lint-ignore --rule rs: the reason\n";
        let files = FileTree {
            files: [
                (PathBuf::from("src/a.png"), File::Image { bytes: 1 }),
                (
                    PathBuf::from("src/a.css"),
                    File::Css {
                        source: css_source.to_owned(),
                        css: CssFile::parse(css_source).unwrap(),
                    },
                ),
                (
                    PathBuf::from("src/a.rs"),
                    File::Rs {
                        source: rs_source.to_owned(),
                        rs: RsFile::parse(rs_source).unwrap(),
                    },
                ),
                (
                    PathBuf::from("src/a.ts"),
                    File::Ts {
                        ts: Box::new(TsFile::parse(Path::new("src/a.ts"), "const a = 1;").unwrap()),
                    },
                ),
                (PathBuf::from("src/a.md"), File::Other),
            ]
            .into(),
        };

        let rules: Vec<_> = check_code_style(&files, &RULES).into_iter().map(|diagnostic| diagnostic.rule.id).collect();
        assert_eq!(rules, ["folder", "asset", "rs-two", "ts"]);
    }

    #[test]
    fn root_that_does_not_exist_is_an_error() {
        assert!(lint(Path::new("does-not-exist"), |_, _| Ok(Vec::new())).unwrap_err().starts_with("does-not-exist: "));
    }
}
