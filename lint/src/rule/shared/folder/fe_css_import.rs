// The CSS file does not have the name `index.css`.
// Give the file the name `index.css` and put it in the folder of its component, or move it to `style`.
// `index.tsx` in the same folder does not import this CSS file.
// Add `import "./index.css";` to the `index.tsx` in the same folder, or remove the CSS file.
// Why a lint rule: Each CSS file comes with the component that uses it, so a CSS file with no component is not in the bundle by accident and is not left behind.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::File;
use crate::file::place::{Place, file_name, in_src};
use crate::file::ts::TsFile;
use crate::file::ts::kind::Kind;
use crate::file_tree::FileTree;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "css-import",
    reason: Some("Each CSS file comes with the component that uses it, so a CSS file with no component is not in the bundle by accident and is not left behind."),
};

const NAME: &str = "index.css";
const IMPORT: &str = "./index.css";
/// The folder of the CSS files that have no component, such as the tokens.
const SHARED: &str = "style";

pub fn diagnose(files: &FileTree, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for (path, file) in files.files() {
        if !matches!(file, File::Css { .. }) || !in_src(path, srcs) || Place::new(path, srcs).in_folder(SHARED) {
            continue;
        }
        if file_name(path) != NAME {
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
        if !matches!(component, Some(File::Ts { ts, .. }) if imports_css(ts)) {
            diagnostics.push(Diagnostic::ian_lint(
                Path::new(path),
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

fn imports_css(file: &TsFile) -> bool {
    file.nodes.iter().any(|node| matches!(&node.kind, Kind::Import { from, .. } if from == IMPORT))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::shared::folder::tests::tree_of;

    fn problems(files: &[(&str, &str)]) -> Vec<(String, String)> {
        let found = diagnose(&tree_of(files), &[PathBuf::from("web/src")]);
        found.into_iter().map(|item| (item.path.display().to_string(), item.problem)).collect()
    }

    #[test]
    fn a_css_file_that_its_component_imports_passes() {
        let files = [
            ("web/src/index.css", ""),
            ("web/src/index.tsx", "import \"./index.css\";\n"),
            ("web/src/component/Button/index.css", ""),
            ("web/src/component/Button/index.tsx", "import {Show} from \"solid-js\";\nimport \"./index.css\";\n"),
            ("web/src/style/tokens.css", ""),
            ("web/src/style/theme-dark.css", ""),
            ("web/other/extra.css", ""),
        ];
        assert!(problems(&files).is_empty());
    }

    #[test]
    fn a_css_file_with_a_different_name_or_with_no_import_fails() {
        let files = [
            ("web/src/component/Button/button.css", ""),
            ("web/src/component/Button/index.tsx", "import \"./button.css\";\n"),
            ("web/src/component/Card/index.css", ""),
            ("web/src/component/Card/index.tsx", "import \"../Button/index.css\";\n"),
            ("web/src/page/login/Main/index.css", ""),
            ("web/src/page/login/Main/Form.tsx", "import \"./index.css\";\n"),
        ];
        assert_eq!(
            problems(&files),
            [
                ("web/src/component/Button/button.css".to_owned(), "The CSS file does not have the name `index.css`.".to_owned()),
                (
                    "web/src/component/Card/index.css".to_owned(),
                    "`index.tsx` in the same folder does not import this CSS file.".to_owned()
                ),
                (
                    "web/src/page/login/Main/index.css".to_owned(),
                    "`index.tsx` in the same folder does not import this CSS file.".to_owned()
                ),
            ]
        );
    }
}
