use std::collections::BTreeSet;
use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::path::PathExt as _;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "module-shape",
    reason: Some("Each module is a folder, so a file imports the module by the folder name and its types from `type.ts`."),
};

const FOLDER: &str = "src/module";
const INDEX: &str = "index.ts";
const FILES: [&str; 2] = [INDEX, "type.ts"];

pub fn diagnose(_root: &Path, files: &FileTree) -> Vec<Diagnostic> {
    let module = Path::new(FOLDER);
    let checked: Vec<&Path> = files.files_below(module).into_iter().filter(|path| is_checked(path)).collect();
    let mut diagnostics = Vec::new();
    if checked.is_empty() {
        return diagnostics;
    }
    if !files.has_file(&module.join(INDEX)) {
        diagnostics.push(Diagnostic::ian_lint(
            module,
            1,
            1,
            RULE,
            "The `module` folder has no `index.ts`.",
            "Add `index.ts` for the module registration.",
        ));
    }
    let mut folders = BTreeSet::new();
    for path in checked {
        if path.parent() != Some(module) {
            folders.extend(path.ancestors().find(|dir| dir.parent() == Some(module)));
            continue;
        }
        let name = path.name().unwrap_or_default();
        if name != INDEX && !name.ends_with(".css") {
            diagnostics.push(Diagnostic::ian_lint(
                path,
                1,
                1,
                RULE,
                format!("The file `{name}` is directly in the `module` folder."),
                "Move the file into a module folder, or remove it.",
            ));
        }
    }
    for folder in folders {
        for name in FILES {
            if !files.has_file(&folder.join(name)) {
                diagnostics.push(Diagnostic::ian_lint(
                    folder,
                    1,
                    1,
                    RULE,
                    format!("The module folder has no `{name}`."),
                    "Add `index.ts` for the code of the module and `type.ts` for its types.",
                ));
            }
        }
    }
    diagnostics
}

/// A TypeScript file that is not a `.d.ts` file, or a CSS file. A folder with only other files, such as images, is not
/// a module folder.
fn is_checked(path: &Path) -> bool {
    let name = path.name().unwrap_or_default();
    name.ends_with(".css") || ((name.ends_with(".ts") || name.ends_with(".tsx")) && !name.ends_with(".d.ts"))
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::path::PathBuf;

    use ian_lint_core::file::File;

    use super::diagnose;

    use crate::tests::tree;

    #[test]
    fn a_module_folder_with_the_two_files_passes() {
        let files = tree(&["src/module/index.ts", "src/module/account/index.ts", "src/module/account/type.ts"]);
        assert!(diagnose(Path::new(""), &files).is_empty());
    }

    #[test]
    fn a_module_folder_with_the_index_passes() {
        let files = tree(&["src/module/index.ts"]);
        assert!(diagnose(Path::new(""), &files).is_empty());
    }

    #[test]
    fn a_module_folder_without_the_index_fails() {
        let files = tree(&["src/module/account/index.ts", "src/module/account/type.ts"]);
        let found = diagnose(Path::new(""), &files);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].path, PathBuf::from("src/module"));
        assert_eq!(found[0].rule.id, "module-shape");
        assert_eq!(found[0].problem, "The `module` folder has no `index.ts`.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Add `index.ts` for the module registration.");
    }

    #[test]
    fn a_typescript_file_directly_in_the_module_folder_fails() {
        let files = tree(&["src/module/index.ts", "src/module/account.ts"]);
        let found = diagnose(Path::new(""), &files);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].path, PathBuf::from("src/module/account.ts"));
        assert_eq!(found[0].problem, "The file `account.ts` is directly in the `module` folder.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Move the file into a module folder, or remove it.");
    }

    #[test]
    fn a_folder_that_is_not_a_module_folder_passes() {
        let files = tree(&[
            "src/module/index.ts",
            "src/module/account/index.ts",
            "src/module/account/type.ts",
            "src/module/account/part/helper.ts",
            "src/page/login/context.ts",
        ]);
        assert!(diagnose(Path::new(""), &files).is_empty());
    }

    #[test]
    fn a_module_folder_without_a_file_fails() {
        let files = tree(&["src/module/index.ts", "src/module/account/index.tsx"]);
        let found = diagnose(Path::new(""), &files);
        let problems: Vec<_> = found.iter().map(|item| item.problem.as_str()).collect();
        assert_eq!(problems, ["The module folder has no `index.ts`.", "The module folder has no `type.ts`.",]);
        assert_eq!(found[0].path, PathBuf::from("src/module/account"));
        assert_eq!(found[0].rule.id, "module-shape");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Add `index.ts` for the code of the module and `type.ts` for its types.");
    }

    #[test]
    fn a_file_that_no_rule_reads_is_not_checked() {
        let mut files = tree(&[
            "src/module/index.ts",
            "src/module/index.css",
            "src/module/global.d.ts",
            "src/module/type/account.d.ts",
            "module/account/index.ts",
        ]);
        files.files.insert(Path::new("src/module/README.md").to_path_buf(), File::Other.into());
        files.files.insert(Path::new("src/module/asset/logo.svg").to_path_buf(), File::Image { bytes: 1 }.into());
        assert!(diagnose(Path::new(""), &files).is_empty());

        let mut other_files = tree(&["src/index.tsx"]);
        other_files.files.insert(Path::new("src/module/account/README.md").to_path_buf(), File::Other.into());
        assert!(diagnose(Path::new(""), &other_files).is_empty());
    }
}
