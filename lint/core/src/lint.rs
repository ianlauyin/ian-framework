pub mod config;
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
use crate::lint::config::LintConfig;
use crate::lint::rule::Rules;
use crate::lint::shared_rules::SHARED_RULES;
use crate::tool;
use crate::tool::LinterResult;

/// Runs the shared rules and the `extended` rules, which are the rules that the linter adds, on each side of the root.
pub fn lint(root: &Path, extended: &Rules, config: &LintConfig) -> LinterResult {
    let root = fs::canonicalize(root).map_err(|error| format!("{}: {error}", root.display()))?;
    let (fe, be) = config.read_sides(&root)?;
    let rule_sets = [&SHARED_RULES, extended];
    let mut diagnostics = Vec::new();
    if let (Some((folder, fe_files)), Some((_, be_files))) = (&fe, &be) {
        for diagnose in rule_sets.iter().flat_map(|rules| rules.project_structure) {
            diagnostics.extend(from_root(folder, diagnose(&root, fe_files, be_files)));
        }
    }
    if let Some((folder, files)) = fe {
        diagnostics.extend(from_root(folder, check_fe(&root.join(folder), &files, &rule_sets)?));
    }
    if let Some((folder, files)) = be {
        diagnostics.extend(from_root(folder, check_rs(&root.join(folder), &files, &rule_sets)));
    }
    Ok(diagnostics)
}

/// A rule gives a path relative to the folder of its side. The report gives a path relative to the root.
fn from_root(folder: &Path, diagnostics: Vec<Diagnostic>) -> impl Iterator<Item = Diagnostic> {
    diagnostics.into_iter().map(move |mut diagnostic| {
        diagnostic.path = folder.join(diagnostic.path);
        diagnostic
    })
}

/// Checks a frontend package: runs Biome and Stylelint at the same time as the rules.
///
/// Returns at the first linter error and does not wait for the other linter: its child process continues to its end.
#[expect(clippy::expect_used, clippy::unwrap_in_result, reason = "A linter thread panics only on a bug in this program.")]
fn check_fe(root: &Path, files: &FileTree, rule_sets: &[&Rules]) -> LinterResult {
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

    let mut diagnostics = check_fe_rules(root, files, rule_sets);
    diagnostics.extend(results.recv().expect("a linter thread panicked")?);
    diagnostics.extend(results.recv().expect("a linter thread panicked")?);
    Ok(diagnostics)
}

/// Runs the `fe_structure` rules of each set on the tree, and the image, CSS, and TypeScript rules on each file.
pub fn check_fe_rules(root: &Path, files: &FileTree, rule_sets: &[&Rules]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for diagnose in rule_sets.iter().flat_map(|rules| rules.fe_structure) {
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
            File::Ts { ts } => {
                let mut found = Vec::new();
                for diagnose in rule_sets.iter().flat_map(|rules| rules.ts) {
                    found.extend(diagnose(path, ts));
                }
                diagnostics.extend(lint_ignore::filter_diagnostics(found, ts.semantic.source_text()));
            }
            File::Rs { .. } | File::Other => {}
        }
    }
    diagnostics
}

/// Runs the `rs_structure` rules of each set on the tree, and the Rust rules on each file.
pub fn check_rs(root: &Path, files: &FileTree, rule_sets: &[&Rules]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for diagnose in rule_sets.iter().flat_map(|rules| rules.rs_structure) {
        diagnostics.extend(diagnose(root, files));
    }
    for (path, file) in files.files() {
        let File::Rs { source, rs } = file else { continue };
        let mut found = Vec::new();
        for diagnose in rule_sets.iter().flat_map(|rules| rules.rs) {
            found.extend(diagnose(path, rs));
        }
        diagnostics.extend(lint_ignore::filter_diagnostics(found, source));
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::fs;
    use std::path::Path;
    use std::path::PathBuf;
    use std::process;

    use super::check_fe_rules;
    use super::check_rs;
    use super::lint;

    use crate::diagnostic::Diagnostic;
    use crate::file::File;
    use crate::file::css::CssFile;
    use crate::file::rs::RsFile;
    use crate::file::ts::TsFile;
    use crate::file_tree::FileTree;
    use crate::lint::config::LintConfig;
    use crate::lint::rule::Rule;
    use crate::lint::rule::Rules;

    fn report(path: &Path, id: &'static str) -> Vec<Diagnostic> {
        vec![Diagnostic::ian_lint(path, 1, 1, Rule { id, reason: None }, "problem", "fix")]
    }

    const RULES: Rules = Rules {
        project_structure: &[],
        fe_structure: &[|_, files| report(Path::new(""), if files.has_dir(Path::new("src")) { "fe-folder" } else { "no-src" })],
        rs_structure: &[|_, files| report(Path::new(""), if files.has_dir(Path::new("src")) { "rs-folder" } else { "no-src" })],
        image: &[|path, _| report(path, "image")],
        css: &[|path, _| report(path, "css")],
        rs: &[|path, _| report(path, "rs"), |path, _| report(path, "rs-two")],
        ts: &[|path, _| report(path, "ts")],
    };

    #[test]
    fn each_check_runs_only_the_rules_of_its_side() {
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

        let ids = |found: Vec<Diagnostic>| -> Vec<_> { found.into_iter().map(|diagnostic| diagnostic.rule.id).collect() };
        assert_eq!(ids(check_fe_rules(Path::new(""), &files, &[&RULES])), ["fe-folder", "image", "ts"]);
        assert_eq!(ids(check_rs(Path::new(""), &files, &[&RULES])), ["rs-folder", "rs-two"]);
    }

    /// The result of `lint` for a root with these files.
    #[expect(clippy::unwrap_in_result, reason = "The helper panics when it cannot use its folder.")]
    fn lint_files(name: &str, be: &str, files: &[(&str, &str)]) -> Result<Vec<(String, &'static str)>, String> {
        let root = env::temp_dir().join(format!("ian-lint-lint-{name}-{}", process::id()));
        for (path, text) in files {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let result = lint(
            &root,
            &RULES,
            &LintConfig {
                fe: Some(Path::new("frontend")),
                be: Some(Path::new(be)),
            },
        );
        fs::remove_dir_all(root).unwrap();
        result.map(|found| found.into_iter().map(|item| (item.path.display().to_string(), item.rule.id)).collect())
    }

    #[test]
    fn a_path_is_relative_to_the_root_and_a_side_with_no_folder_is_not_checked() {
        let files = [("backend/src/a.rs", "")];
        let paths = |name, be| -> Vec<String> { lint_files(name, be, &files).unwrap().into_iter().filter(|(_, id)| *id == "rs").map(|(path, _)| path).collect() };
        assert_eq!(paths("folder", "backend"), ["backend/src/a.rs"]);
        assert_eq!(paths("root", "."), ["./backend/src/a.rs"]);
    }

    #[test]
    fn a_root_with_no_side_is_an_error() {
        let error = lint_files("no-side", "backend", &[("src/a.rs", "")]).unwrap_err();
        assert!(error.ends_with("The root has no frontend folder and no backend folder."), "{error}");
    }

    #[test]
    fn a_file_that_does_not_parse_is_an_error_with_the_folder_of_its_side() {
        let error = lint_files("parse-error", "backend", &[("backend/src/a.rs", "fn (")]).unwrap_err();
        assert!(error.starts_with("backend: src/a.rs: "), "{error}");
    }

    #[test]
    fn root_that_does_not_exist_is_an_error() {
        let config = LintConfig { fe: None, be: Some(Path::new(".")) };
        assert!(lint(Path::new("does-not-exist"), &RULES, &config).unwrap_err().starts_with("does-not-exist: "));
    }
}
