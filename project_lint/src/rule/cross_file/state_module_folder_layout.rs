// The module folder has no `{name}`.
// Add `index.ts` for the code of the module and `types.ts` for its types.
// The `module` folder has no `index.ts`.
// Add `index.ts` for the module registration.
// The file `{name}` is directly in the `module` folder.
// Move the file into a module folder, or remove it.
// Why a lint rule: Each module is a folder, so a file imports the module by the folder name and its types from `types.ts`.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::{file_name, in_src, is_ts_name, strip_current_dir_components};
use crate::file_tree::SourceFileIndex;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "state-module-folder-layout",
    reason: Some("Each module is a folder, so a file imports the module by the folder name and its types from `types.ts`."),
};

const FILES: [&str; 2] = ["index.ts", "types.ts"];

pub fn diagnose(files: &SourceFileIndex, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let folders = files.dirs().into_iter().filter(|path| in_src(path, srcs));
    folders.flat_map(|path| diagnose_folder(path, files, srcs)).collect()
}

fn diagnose_folder(path: &Path, files: &SourceFileIndex, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let path = strip_current_dir_components(path);
    if srcs.iter().any(|src| strip_current_dir_components(src).join("module") == path) {
        return module_index(&path, files).into_iter().chain(direct_files(&path, files)).collect();
    }
    let Some(parent) = path.parent().map(strip_current_dir_components) else {
        return Vec::new();
    };
    if !srcs.iter().any(|src| strip_current_dir_components(src).join("module") == parent) {
        return Vec::new();
    }
    FILES
        .iter()
        .filter(|name| !files.has_file(&path.join(name)))
        .map(|name| {
            Diagnostic::ian_project_lint(
                &path,
                1,
                1,
                RULE,
                format!("The module folder has no `{name}`."),
                "Add `index.ts` for the code of the module and `types.ts` for its types.",
            )
        })
        .collect()
}

fn module_index(path: &Path, files: &SourceFileIndex) -> Option<Diagnostic> {
    if files.has_file(&path.join("index.ts")) {
        return None;
    }
    Some(Diagnostic::ian_project_lint(
        path,
        1,
        1,
        RULE,
        "The `module` folder has no `index.ts`.",
        "Add `index.ts` for the module registration.",
    ))
}

fn direct_files(path: &Path, files: &SourceFileIndex) -> Vec<Diagnostic> {
    files
        .files()
        .map(|(file, _)| file)
        .filter(|file| file.parent() == Some(path))
        .filter(|file| is_ts_name(file_name(file)) && file_name(file) != "index.ts")
        .map(|file| {
            Diagnostic::ian_project_lint(
                file,
                1,
                1,
                RULE,
                format!("The file `{}` is directly in the `module` folder.", file_name(file)),
                "Move the file into a module folder, or remove it.",
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::cross_file::tests::tree;
    use std::path::PathBuf;

    fn srcs() -> Vec<PathBuf> {
        vec![PathBuf::from("web/src")]
    }

    #[test]
    fn a_module_folder_with_the_two_files_passes() {
        let files = tree(&["web/src/module/index.ts", "web/src/module/account/index.ts", "web/src/module/account/types.ts"]);
        assert!(diagnose(&files, &srcs()).is_empty());
    }

    #[test]
    fn a_module_folder_with_the_index_passes() {
        let files = tree(&["web/src/module/index.ts"]);
        assert!(diagnose(&files, &srcs()).is_empty());
    }

    #[test]
    fn a_module_folder_without_the_index_fails() {
        let files = tree(&["web/src/module/account/index.ts", "web/src/module/account/types.ts"]);
        let found = diagnose(&files, &srcs());
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].path, PathBuf::from("web/src/module"));
        assert_eq!(found[0].rule.id, "state-module-folder-layout");
        assert_eq!(found[0].problem, "The `module` folder has no `index.ts`.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Add `index.ts` for the module registration.");
    }

    #[test]
    fn a_typescript_file_directly_in_the_module_folder_fails() {
        let files = tree(&["web/src/module/index.ts", "web/src/module/account.ts"]);
        let found = diagnose(&files, &srcs());
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].path, PathBuf::from("web/src/module/account.ts"));
        assert_eq!(found[0].problem, "The file `account.ts` is directly in the `module` folder.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Move the file into a module folder, or remove it.");
    }

    #[test]
    fn a_folder_that_is_not_a_module_folder_passes() {
        let files = tree(&[
            "web/src/module/index.ts",
            "web/src/module/account/index.ts",
            "web/src/module/account/types.ts",
            "web/src/module/account/part/helper.ts",
            "web/src/page/login/controller.ts",
        ]);
        assert!(diagnose(&files, &srcs()).is_empty());
    }

    #[test]
    fn a_module_folder_without_a_file_fails() {
        let files = tree(&["web/src/module/index.ts", "web/src/module/account/index.tsx"]);
        let found = diagnose(&files, &srcs());
        let problems: Vec<_> = found.iter().map(|item| item.problem.as_str()).collect();
        assert_eq!(problems, ["The module folder has no `index.ts`.", "The module folder has no `types.ts`.",]);
        assert_eq!(found[0].path, PathBuf::from("web/src/module/account"));
        assert_eq!(found[0].rule.id, "state-module-folder-layout");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Add `index.ts` for the code of the module and `types.ts` for its types.");
    }
}
