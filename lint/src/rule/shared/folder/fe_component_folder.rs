// The component folder has no `index.tsx`.
// Add an `index.tsx` that exports the component.
// The file is directly in `component`.
// Move the file to a component folder.
// Why a lint rule: Each component is a folder, so a file imports the component by the folder name.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::{in_src, without_dot};
use crate::file_tree::FileTree;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "component-folder",
    reason: Some("Each component is a folder, so a file imports the component by the folder name."),
};

pub fn diagnose(files: &FileTree, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let folders = files.dirs().into_iter().filter(|path| in_src(path, srcs));
    let mut diagnostics: Vec<Diagnostic> = folders.flat_map(|path| diagnose_folder(path, files, srcs)).collect();
    for src in srcs {
        let component = without_dot(src).join("component");
        for path in files.files_below(&component) {
            if path.parent() == Some(&component) {
                diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, "The file is directly in `component`.", "Move the file to a component folder."));
            }
        }
    }
    diagnostics
}

fn diagnose_folder(path: &Path, files: &FileTree, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let Some(parent) = path.parent().map(without_dot) else {
        return Vec::new();
    };
    if !srcs.iter().any(|src| without_dot(src).join("component") == parent) || files.has_file(&path.join("index.tsx")) {
        return Vec::new();
    }
    vec![Diagnostic::ian_lint(
        path,
        1,
        1,
        RULE,
        "The component folder has no `index.tsx`.",
        "Add an `index.tsx` that exports the component.",
    )]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::shared::folder::tests::tree;
    use std::path::PathBuf;

    fn srcs() -> Vec<PathBuf> {
        vec![PathBuf::from("web/src")]
    }

    #[test]
    fn a_component_folder_with_an_index_passes() {
        let files = tree(&["web/src/component/Button/index.tsx"]);
        assert!(diagnose(&files, &srcs()).is_empty());
    }

    #[test]
    fn a_folder_that_is_not_a_component_folder_passes() {
        let files = tree(&["web/src/component/Button/index.tsx", "web/src/component/Button/asset/icon.ts", "web/src/page/login/context.ts"]);
        assert!(diagnose(&files, &srcs()).is_empty());
    }

    #[test]
    fn a_file_directly_in_the_component_folder_fails() {
        let files = tree(&["web/src/component/Button/index.tsx", "web/src/component/SaveButton.tsx", "web/src/component/util.ts"]);
        let found = diagnose(&files, &srcs());
        let problems: Vec<_> = found.iter().map(|item| (item.path.to_str(), item.problem.as_str())).collect();
        assert_eq!(
            problems,
            [
                (Some("web/src/component/SaveButton.tsx"), "The file is directly in `component`."),
                (Some("web/src/component/util.ts"), "The file is directly in `component`."),
            ]
        );
    }

    #[test]
    fn a_component_folder_without_an_index_fails() {
        let files = tree(&["web/src/component/Button/Button.tsx"]);
        let found = diagnose(&files, &srcs());
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].path, PathBuf::from("web/src/component/Button"));
        assert_eq!(found[0].rule.id, "component-folder");
        assert_eq!(found[0].problem, "The component folder has no `index.tsx`.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Add an `index.tsx` that exports the component.");
    }
}
