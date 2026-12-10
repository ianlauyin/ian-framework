use std::path::PathBuf;

use ian_lint::file_tree::FileTree;
use ian_lint::rule::folder::fe_module_folder::diagnose;

fn tree(paths: &[&str]) -> FileTree {
    FileTree {
        root: PathBuf::new(),
        files: paths.iter().map(PathBuf::from).collect(),
    }
}

fn srcs() -> Vec<PathBuf> {
    vec![PathBuf::from("web/src")]
}

#[test]
fn a_module_folder_with_the_two_files_passes() {
    let files = tree(&[
        "web/src/module/index.ts",
        "web/src/module/account/index.ts",
        "web/src/module/account/type.ts",
    ]);
    assert!(diagnose(&files, &srcs()).is_empty());
}

#[test]
fn a_module_folder_with_the_index_passes() {
    let files = tree(&["web/src/module/index.ts"]);
    assert!(diagnose(&files, &srcs()).is_empty());
}

#[test]
fn a_module_folder_without_the_index_fails() {
    let files = tree(&[
        "web/src/module/account/index.ts",
        "web/src/module/account/type.ts",
    ]);
    let found = diagnose(&files, &srcs());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].path, PathBuf::from("web/src/module"));
    assert_eq!(found[0].rule.id, "module-shape");
    assert_eq!(found[0].problem, "The `module` folder has no `index.ts`.");
    assert_eq!(found[0].fix, "Add `index.ts` for the module registration.");
}

#[test]
fn a_typescript_file_directly_in_the_module_folder_fails() {
    let files = tree(&["web/src/module/index.ts", "web/src/module/account.ts"]);
    let found = diagnose(&files, &srcs());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].path, PathBuf::from("web/src/module/account.ts"));
    assert_eq!(
        found[0].problem,
        "The file `account.ts` is directly in the `module` folder."
    );
    assert_eq!(
        found[0].fix,
        "Move the file into a module folder, or remove it."
    );
}

#[test]
fn a_folder_that_is_not_a_module_folder_passes() {
    let files = tree(&[
        "web/src/module/index.ts",
        "web/src/module/account/index.ts",
        "web/src/module/account/type.ts",
        "web/src/module/account/part/helper.ts",
        "web/src/page/login/context.ts",
    ]);
    assert!(diagnose(&files, &srcs()).is_empty());
}

#[test]
fn a_module_folder_without_a_file_fails() {
    let files = tree(&[
        "web/src/module/index.ts",
        "web/src/module/account/index.tsx",
    ]);
    let found = diagnose(&files, &srcs());
    let problems: Vec<_> = found.iter().map(|item| item.problem.as_str()).collect();
    assert_eq!(
        problems,
        [
            "The module folder has no `index.ts`.",
            "The module folder has no `type.ts`.",
        ]
    );
    assert_eq!(found[0].path, PathBuf::from("web/src/module/account"));
    assert_eq!(found[0].rule.id, "module-shape");
    assert_eq!(
        found[0].fix,
        "Add `index.ts` for the code of the module and `type.ts` for its types."
    );
}
