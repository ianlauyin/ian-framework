use std::path::Path;
use std::path::PathBuf;

use ian_lint_core::file::File;
use ian_lint_core::file::css::CssFile;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::check_fe_rules;
use ian_lint_core::lint::rule::CssDiagnose;
use ian_lint_core::lint::rule::Rules;

pub(crate) const BUTTON: &str = "src/component/Button/index.css";
pub(crate) const FOOTER: &str = "src/page/main/Footer/index.css";

/// The errors of one rule for one file, as `<path>:<line> <problem> | <fix>`. An ignore comment in the source is obeyed.
pub(crate) fn check(path: &str, diagnose: CssDiagnose, css: &str) -> Vec<String> {
    let path = PathBuf::from(path);
    let file = File::Css {
        source: css.to_owned(),
        css: CssFile::parse(css).expect("the source is parsed"),
    };
    let files = FileTree { files: [(path, file.into())].into() };
    check_fe_rules(Path::new(""), &files, &[&Rules { css: &[diagnose], ..Rules::default() }])
        .into_iter()
        .map(|diagnostic| format!("{}:{} {} | {}", diagnostic.path.display(), diagnostic.line, diagnostic.problem, diagnostic.fix.unwrap_or_default()))
        .collect()
}
