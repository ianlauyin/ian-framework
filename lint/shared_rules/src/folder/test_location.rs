use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::File;
use ian_lint_core::file::path::PathExt as _;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "test-location",
    reason: Some("A test is easy to match with its source only when its folder path in `tests/` is the same as in `src/`."),
};

pub fn diagnose(files: &FileTree) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for (path, file) in files.files() {
        let File::Ts { .. } = file else { continue };
        let name = path.name().unwrap_or_default();
        if !name.contains(".test.") && !name.contains(".spec.") {
            continue;
        }
        if let Some(diagnostic) = diagnose_test(files, path) {
            diagnostics.push(diagnostic);
        }
    }
    diagnostics
}

fn diagnose_test(files: &FileTree, path: &Path) -> Option<Diagnostic> {
    let folder = path.parent()?;
    let test_root = folder
        .ancestors()
        .find(|dir| dir.ends_with("tests") && dir.parent().is_some_and(|package| files.has_dir(&package.join("src"))));

    let Some(test_root) = test_root else {
        let problem = "This test is not in the `tests/` folder next to `src/`.";
        let fix = "Move it to `tests/`, with the folder path of its source: the test of `src/util/format.ts` is `tests/util/format.test.ts`.";
        return Some(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
    };

    let src_folder = test_root.parent()?.join("src").join(folder.strip_prefix(test_root).ok()?);
    if files.has_dir(&src_folder) {
        return None;
    }
    let problem = format!("This test has no source folder: `{}` does not exist.", src_folder.display());
    let fix = "Move it to the folder in `tests/` that has the folder path of its source in `src/`.";
    Some(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix))
}
