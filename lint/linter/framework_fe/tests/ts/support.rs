use std::path::Path;
use std::path::PathBuf;

use ian_lint_core::file::File;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::check_fe_rules;
use ian_lint_core::lint::rule::Rules;
use ian_lint_core::lint::rule::TsDiagnose;

pub(crate) const COMPONENT: &str = "src/component/Footer/index.tsx";
pub(crate) const UTIL: &str = "src/util/clone.ts";

/// The errors of one rule for one file, as `<line> <problem> | <fix>`. An ignore comment in the source is obeyed.
pub(crate) fn check(path: &str, diagnose: TsDiagnose, source: &str) -> Vec<String> {
    let path = PathBuf::from(path);
    let ts = TsFile::parse(&path, source).expect("the source is parsed");
    let file = File::Ts { ts: Box::new(ts) };
    let files = FileTree { files: [(path, file.into())].into() };
    let mut diagnostics = check_fe_rules(Path::new(""), &files, &[&Rules { ts: &[diagnose], ..Rules::default() }]);
    diagnostics.sort();
    diagnostics
        .into_iter()
        .map(|diagnostic| format!("{} {} | {}", diagnostic.line, diagnostic.problem, diagnostic.fix.unwrap_or_default()))
        .collect()
}
