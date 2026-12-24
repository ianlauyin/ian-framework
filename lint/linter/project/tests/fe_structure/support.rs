use std::path::Path;
use std::path::PathBuf;

use ian_lint_core::file::File;
use ian_lint_core::file::css::CssFile;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::StructureDiagnose;

pub(crate) const FOOTER: &str = "src/component/Footer/index.css";

/// The errors of one rule for a tree with each `(path, source)` CSS or TypeScript file, as `<path>:<line> <problem> | <fix>`.
pub(crate) fn check_sources(diagnose: StructureDiagnose, sources: &[(&str, &str)]) -> Vec<String> {
    let files = sources.iter().map(|(path, source)| {
        let path = PathBuf::from(path);
        let file = if path.extension().is_some_and(|extension| extension == "css") {
            let css = CssFile::parse(source).expect("the source is parsed");
            File::Css { source: (*source).to_owned(), css }
        } else {
            let ts = TsFile::parse(&path, source).expect("the source is parsed");
            File::Ts { ts: Box::new(ts) }
        };
        (path, file.into())
    });
    diagnose(Path::new(""), &FileTree { files: files.collect() })
        .into_iter()
        .map(|diagnostic| format!("{}:{} {} | {}", diagnostic.path.display(), diagnostic.line, diagnostic.problem, diagnostic.fix.unwrap_or_default()))
        .collect()
}

/// The errors for the `index.css` at `path` and the `index.tsx` in its folder.
pub(crate) fn check_css(path: &str, diagnose: StructureDiagnose, css: &str, tsx: Option<&str>) -> Vec<String> {
    let tsx_path = Path::new(path).with_file_name("index.tsx");
    let mut sources = vec![(path, css)];
    if let Some(tsx) = tsx {
        sources.push((tsx_path.to_str().expect("the path is UTF-8"), tsx));
    }
    check_sources(diagnose, &sources)
}
