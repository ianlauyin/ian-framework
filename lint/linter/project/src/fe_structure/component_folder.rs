use std::collections::BTreeSet;
use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::path::PathExt as _;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "component-folder",
    reason: Some("Each component is a folder, so a file imports the component by the folder name."),
};

const FOLDER: &str = "src/component";

pub fn diagnose(_root: &Path, files: &FileTree) -> Vec<Diagnostic> {
    let component = Path::new(FOLDER);
    let mut folders = BTreeSet::new();
    let mut direct_files = Vec::new();
    for path in files.files_below(component) {
        if !is_checked(path) {
            continue;
        }
        if path.parent() == Some(component) {
            direct_files.push(path);
        } else if let Some(folder) = path.ancestors().find(|dir| dir.parent() == Some(component)) {
            folders.insert(folder);
        }
    }
    let mut diagnostics = Vec::new();
    for folder in folders {
        if !files.has_file(&folder.join("index.tsx")) {
            diagnostics.push(Diagnostic::ian_lint(
                folder,
                1,
                1,
                RULE,
                "The component folder has no `index.tsx`.",
                "Add an `index.tsx` that exports the component.",
            ));
        }
    }
    for path in direct_files {
        diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, "The file is directly in `component`.", "Move the file to a component folder."));
    }
    diagnostics
}

/// A TypeScript file that is not a `.d.ts` file, or a CSS file. A folder with only other files, such as images, is not
/// a component folder.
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
    fn a_component_folder_with_an_index_passes() {
        let files = tree(&["src/component/Button/index.tsx"]);
        assert!(diagnose(Path::new(""), &files).is_empty());
    }

    #[test]
    fn a_folder_that_is_not_a_component_folder_passes() {
        let files = tree(&["src/component/Button/index.tsx", "src/component/Button/asset/icon.ts", "src/page/login/context.ts"]);
        assert!(diagnose(Path::new(""), &files).is_empty());
    }

    #[test]
    fn a_file_directly_in_the_component_folder_fails() {
        let files = tree(&["src/component/Button/index.tsx", "src/component/SaveButton.tsx", "src/component/util.ts"]);
        let found = diagnose(Path::new(""), &files);
        let problems: Vec<_> = found.iter().map(|item| (item.path.to_str(), item.problem.as_str())).collect();
        assert_eq!(
            problems,
            [
                (Some("src/component/SaveButton.tsx"), "The file is directly in `component`."),
                (Some("src/component/util.ts"), "The file is directly in `component`."),
            ]
        );
    }

    #[test]
    fn a_component_folder_without_an_index_fails() {
        let files = tree(&["src/component/Button/Button.tsx"]);
        let found = diagnose(Path::new(""), &files);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].path, PathBuf::from("src/component/Button"));
        assert_eq!(found[0].rule.id, "component-folder");
        assert_eq!(found[0].problem, "The component folder has no `index.tsx`.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Add an `index.tsx` that exports the component.");
    }

    #[test]
    fn a_file_that_no_rule_reads_is_not_checked() {
        let mut files = tree(&["src/component/Button/index.tsx", "src/component/global.d.ts", "src/component/Icon/icon.d.ts", "component/Card/Card.tsx"]);
        files.files.insert(Path::new("src/component/README.md").to_path_buf(), File::Other.into());
        files.files.insert(Path::new("src/component/logo.svg").to_path_buf(), File::Image { bytes: 1 }.into());
        files.files.insert(Path::new("src/component/asset/logo.svg").to_path_buf(), File::Image { bytes: 1 }.into());
        assert!(diagnose(Path::new(""), &files).is_empty());
    }
}
