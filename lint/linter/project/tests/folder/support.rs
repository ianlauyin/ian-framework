use std::path::{Path, PathBuf};

use ian_lint_core::file::File;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::FolderDiagnose;

pub(crate) const FOOTER: &str = "src/component/Footer/index.css";

/// The errors of one rule for a tree with each `(path, source)` file, as `<path>:<line> <problem> | <fix>`.
pub(crate) fn check_sources(diagnose: FolderDiagnose, sources: &[(&str, &str)]) -> Vec<String> {
    let files = sources.iter().map(|(path, source)| {
        let path = PathBuf::from(path);
        let file = File::parse(&path, (*source).to_owned()).expect("the source is parsed");
        (path, file)
    });
    diagnose(&FileTree { files: files.collect() })
        .into_iter()
        .map(|diagnostic| format!("{}:{} {} | {}", diagnostic.path.display(), diagnostic.line, diagnostic.problem, diagnostic.fix.unwrap_or_default()))
        .collect()
}

/// The errors for the `index.css` at `path` and the `index.tsx` in its folder.
pub(crate) fn check_css(path: &str, diagnose: FolderDiagnose, css: &str, tsx: Option<&str>) -> Vec<String> {
    let tsx_path = Path::new(path).with_file_name("index.tsx");
    let mut sources = vec![(path, css)];
    if let Some(tsx) = tsx {
        sources.push((tsx_path.to_str().expect("the path is UTF-8"), tsx));
    }
    check_sources(diagnose, &sources)
}
