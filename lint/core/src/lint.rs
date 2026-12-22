pub mod lint_ignore;
pub mod rule;
pub mod shared_rules;

use std::fs;
use std::path::Path;
use std::sync::mpsc;
use std::thread;

use crate::diagnostic::Diagnostic;
use crate::file::File;
use crate::file_tree::FileTree;
use crate::lint::rule::Rules;
use crate::lint::shared_rules::SHARED_RULES;
use crate::tool;
use crate::tool::LinterResult;

/// Runs the shared rules and the `extended` rules, which are the rules that the linter adds.
///
/// The root is a frontend package when it has a `package.json`. If not, it is a backend crate.
pub fn lint(root: &Path, extended: &Rules) -> LinterResult {
    let root = fs::canonicalize(root).map_err(|error| format!("{}: {error}", root.display()))?;
    let files = FileTree::walk(&root, &root)?;
    if root.join("package.json").is_file() {
        lint_with_tools(&root, &files, extended)
    } else {
        Ok(check_lint(&root, &files, &[&SHARED_RULES, extended]))
    }
}

/// Runs Biome and Stylelint at the same time as the rules.
///
/// Returns at the first linter error and does not wait for the other linter: its child process continues to its end.
#[expect(clippy::unwrap_in_result, reason = "A linter thread panics only on a bug in this program.")]
fn lint_with_tools(root: &Path, files: &FileTree, extended: &Rules) -> LinterResult {
    let (sender, results) = mpsc::channel();
    thread::spawn({
        let sender = sender.clone();
        let root = root.to_path_buf();
        move || sender.send(tool::biome::run(&root))
    });
    thread::spawn({
        let has_css = tool::stylelint::has_input(files);
        let root = root.to_path_buf();
        move || sender.send(if has_css { tool::stylelint::run(&root) } else { Ok(Vec::new()) })
    });

    let mut diagnostics = check_lint(root, files, &[&SHARED_RULES, extended]);
    diagnostics.extend(results.recv().expect("a linter thread panicked")?);
    diagnostics.extend(results.recv().expect("a linter thread panicked")?);
    Ok(diagnostics)
}

/// Runs the `fe` rules of each set on the tree, and the file rules on each file.
pub fn check_lint(root: &Path, files: &FileTree, rule_sets: &[&Rules]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for diagnose in rule_sets.iter().flat_map(|rules| rules.fe) {
        diagnostics.extend(diagnose(root, files));
    }
    for (path, file) in files.files() {
        match file {
            File::Image { bytes } => {
                for diagnose in rule_sets.iter().flat_map(|rules| rules.image) {
                    diagnostics.extend(diagnose(path, *bytes));
                }
            }
            File::Css { source, css } => {
                let mut found = Vec::new();
                for diagnose in rule_sets.iter().flat_map(|rules| rules.css) {
                    found.extend(diagnose(path, css));
                }
                diagnostics.extend(lint_ignore::filter_diagnostics(found, source));
            }
            File::Rs { source, rs } => {
                let mut found = Vec::new();
                for diagnose in rule_sets.iter().flat_map(|rules| rules.rs) {
                    found.extend(diagnose(path, rs));
                }
                diagnostics.extend(lint_ignore::filter_diagnostics(found, source));
            }
            File::Ts { ts } => {
                let mut found = Vec::new();
                for diagnose in rule_sets.iter().flat_map(|rules| rules.ts) {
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

    use super::{check_lint, lint};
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
        fe: &[|_, files| report(Path::new(""), if files.has_dir(Path::new("src")) { "folder" } else { "no-src" })],
        image: &[|path, _| report(path, "image")],
        css: &[|path, _| report(path, "css")],
        rs: &[|path, _| report(path, "rs"), |path, _| report(path, "rs-two")],
        ts: &[|path, _| report(path, "ts")],
    };

    #[test]
    fn check_lint_runs_the_fe_rules_and_the_rules_of_each_file() {
        let css_source = ".a {} /* ian-lint-ignore --rule css: the reason */";
        let rs_source = "fn a() {} // ian-lint-ignore --rule rs: the reason\n";
        let files = FileTree {
            files: [
                (PathBuf::from("src/a.png"), File::Image { bytes: 1 }.into()),
                (
                    PathBuf::from("src/a.css"),
                    File::Css {
                        source: css_source.to_owned(),
                        css: CssFile::parse(css_source).unwrap(),
                    }
                    .into(),
                ),
                (
                    PathBuf::from("src/a.rs"),
                    File::Rs {
                        source: rs_source.to_owned(),
                        rs: RsFile::parse(rs_source).unwrap(),
                    }
                    .into(),
                ),
                (
                    PathBuf::from("src/a.ts"),
                    File::Ts {
                        ts: Box::new(TsFile::parse(Path::new("src/a.ts"), "const a = 1;").unwrap()),
                    }
                    .into(),
                ),
                (PathBuf::from("src/a.md"), File::Other.into()),
            ]
            .into(),
        };

        let rules: Vec<_> = check_lint(Path::new(""), &files, &[&RULES]).into_iter().map(|diagnostic| diagnostic.rule.id).collect();
        assert_eq!(rules, ["folder", "image", "rs-two", "ts"]);
    }

    #[test]
    fn root_that_does_not_exist_is_an_error() {
        assert!(lint(Path::new("does-not-exist"), &RULES).unwrap_err().starts_with("does-not-exist: "));
    }
}
