pub mod config;
pub mod lint_ignore;
pub mod rule;

use std::fs;
use std::path::Path;
use std::thread;

use crate::diagnostic::Diagnostic;
use crate::file::File;
use crate::file_tree::FileTree;
use crate::lint::config::LintConfig;
use crate::lint::rule::Rules;
use crate::tool;
use crate::tool::LinterResult;

/// Runs the rules on each side of the root.
pub fn lint(root: &Path, rules: &Rules, config: &LintConfig) -> LinterResult {
    let root = fs::canonicalize(root).map_err(|error| format!("{}: {error}", root.display()))?;
    let (fe, be) = config.read_sides(&root)?;
    let mut diagnostics = Vec::new();
    if let (Some((folder, fe_files)), Some((_, be_files))) = (&fe, &be) {
        for diagnose in rules.project_structure {
            diagnostics.extend(from_root(folder, diagnose(fe_files, be_files)));
        }
    }
    if let Some((folder, files)) = fe {
        diagnostics.extend(from_root(folder, check_fe(&root.join(folder), &files, rules)?));
    }
    if let Some((folder, files)) = be {
        diagnostics.extend(from_root(folder, check_rs(&files, rules)));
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

/// Checks a frontend package: runs Biome at the same time as the rules.
#[expect(clippy::expect_used, clippy::unwrap_in_result, reason = "The Biome thread panics only on a bug in this program.")]
fn check_fe(root: &Path, files: &FileTree, rules: &Rules) -> LinterResult {
    let biome = thread::spawn({
        let root = root.to_path_buf();
        move || tool::biome::run(&root)
    });

    let mut diagnostics = check_fe_rules(files, rules);
    diagnostics.extend(biome.join().expect("the Biome thread panicked")?);
    Ok(diagnostics)
}

/// Runs the `fe_structure` rules on the tree, and the image, CSS, and TypeScript rules on each file.
pub fn check_fe_rules(files: &FileTree, rules: &Rules) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for diagnose in rules.fe_structure {
        diagnostics.extend(diagnose(files));
    }
    for (path, file) in files.files() {
        match file {
            File::Image { bytes } => {
                for diagnose in rules.image {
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
            File::Ts { ts } => {
                let mut found = Vec::new();
                for diagnose in rules.ts {
                    found.extend(diagnose(path, ts));
                }
                diagnostics.extend(lint_ignore::filter_diagnostics(found, ts.semantic.source_text()));
            }
            File::Rs { .. } | File::Other => {}
        }
    }
    diagnostics
}

/// Runs the `rs_structure` rules on the tree, and the Rust rules on each file.
pub fn check_rs(files: &FileTree, rules: &Rules) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for diagnose in rules.rs_structure {
        diagnostics.extend(diagnose(files));
    }
    for (path, file) in files.files() {
        let File::Rs { source, rs } = file else { continue };
        let mut found = Vec::new();
        for diagnose in rules.rs {
            found.extend(diagnose(path, rs));
        }
        diagnostics.extend(lint_ignore::filter_diagnostics(found, source));
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::path::PathBuf;

    use super::check_fe_rules;
    use super::check_rs;
    use super::from_root;

    use crate::diagnostic::Diagnostic;
    use crate::file::File;
    use crate::file::css::CssFile;
    use crate::file::rs::RsFile;
    use crate::file::ts::TsFile;
    use crate::file_tree::FileTree;
    use crate::lint::rule::Rule;
    use crate::lint::rule::Rules;

    fn report(path: &Path, id: &'static str) -> Vec<Diagnostic> {
        vec![Diagnostic::ian_lint(path, 1, 1, Rule { id, reason: None }, "problem", "fix")]
    }

    const RULES: Rules = Rules {
        project_structure: &[],
        fe_structure: &[|files| report(Path::new(""), if files.has_dir(Path::new("src")) { "fe-folder" } else { "no-src" })],
        rs_structure: &[|files| report(Path::new(""), if files.has_dir(Path::new("src")) { "rs-folder" } else { "no-src" })],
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
        assert_eq!(ids(check_fe_rules(&files, &RULES)), ["fe-folder", "image", "ts"]);
        assert_eq!(ids(check_rs(&files, &RULES)), ["rs-folder", "rs-two"]);
    }

    #[test]
    fn from_root_puts_the_folder_of_the_side_before_each_path() {
        let paths = |folder: &str| -> Vec<_> { from_root(Path::new(folder), report(Path::new("src/a.rs"), "rs")).map(|item| item.path).collect() };
        assert_eq!(paths("backend"), [Path::new("backend/src/a.rs")]);
        assert_eq!(paths("."), [Path::new("./src/a.rs")]);
    }
}
