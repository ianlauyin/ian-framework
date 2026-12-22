use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::File;
use ian_lint_core::file::path::PathExt as _;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "css-import",
    reason: Some("Each CSS file comes with the component that uses it, so a CSS file with no component is not in the bundle by accident and is not left behind."),
};

const NAME: &str = "index.css";
const IMPORT: &str = "./index.css";
/// The folder of the CSS files that have no component, such as the tokens.
const SHARED: &str = "style";

pub fn diagnose(_root: &Path, files: &FileTree) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for (path, file) in files.files() {
        if !matches!(file, File::Css { .. }) || !path.starts_with("src") || path.starts_with("src/style") {
            continue;
        }
        if path.name() != Some(NAME) {
            diagnostics.push(Diagnostic::ian_lint(
                path,
                1,
                1,
                RULE,
                format!("The CSS file does not have the name `{NAME}`."),
                format!("Give the file the name `{NAME}` and put it in the folder of its component, or move it to `{SHARED}`."),
            ));
            continue;
        }
        let component = files.get(&path.with_file_name("index.tsx"));
        if !matches!(component, Some(File::Ts { ts }) if ts.imports().any(|(_, from)| from == IMPORT)) {
            diagnostics.push(Diagnostic::ian_lint(
                path,
                1,
                1,
                RULE,
                "`index.tsx` in the same folder does not import this CSS file.",
                format!("Add `import \"{IMPORT}\";` to the `index.tsx` in the same folder, or remove the CSS file."),
            ));
        }
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::diagnose;
    use crate::fe::tests::tree_of;

    fn problems(files: &[(&str, &str)]) -> Vec<(String, String)> {
        let found = diagnose(Path::new(""), &tree_of(files));
        found.into_iter().map(|item| (item.path.display().to_string(), item.problem)).collect()
    }

    #[test]
    fn a_css_file_that_its_component_imports_passes() {
        let files = [
            ("src/index.css", ""),
            ("src/index.tsx", "import \"./index.css\";\n"),
            ("src/component/Button/index.css", ""),
            ("src/component/Button/index.tsx", "import {Show} from \"solid-js\";\nimport \"./index.css\";\n"),
            ("src/style/tokens.css", ""),
            ("src/style/theme-dark.css", ""),
            ("other/extra.css", ""),
        ];
        assert!(problems(&files).is_empty());
    }

    #[test]
    fn a_css_file_with_a_different_name_or_with_no_import_fails() {
        let files = [
            ("src/component/Button/button.css", ""),
            ("src/component/Button/index.tsx", "import \"./button.css\";\n"),
            ("src/component/Card/index.css", ""),
            ("src/component/Card/index.tsx", "import \"../Button/index.css\";\n"),
            ("src/page/login/Main/index.css", ""),
            ("src/page/login/Main/Form.tsx", "import \"./index.css\";\n"),
        ];
        assert_eq!(
            problems(&files),
            [
                ("src/component/Button/button.css".to_owned(), "The CSS file does not have the name `index.css`.".to_owned()),
                ("src/component/Card/index.css".to_owned(), "`index.tsx` in the same folder does not import this CSS file.".to_owned()),
                ("src/page/login/Main/index.css".to_owned(), "`index.tsx` in the same folder does not import this CSS file.".to_owned()),
            ]
        );
    }
}
