use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU32, Ordering};

use ian_lint::config::Ruleset;
use ian_lint::file::File;
use ian_lint::rule::Rule;
use ian_lint::rule::check::check_file;

pub(crate) const FOOTER: &str = "src/module/main/Footer/index.css";
pub(crate) const BUTTON: &str = "src/component/Button/index.css";

pub(crate) fn check(path: &str, rule: &Rule, css: &str) -> Vec<String> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let root = env::temp_dir().join(format!("ian-lint-css-{}-{}", process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let path = Path::new(path);
    let srcs = [PathBuf::from("src")];
    fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
    fs::write(root.join(path), css).unwrap();
    let file = File::read(&root, path, &srcs, &[]).unwrap().unwrap();
    let checked = check_file(path, &file, &srcs, Ruleset::Project);
    fs::remove_dir_all(&root).unwrap();
    checked
        .into_iter()
        .filter(|diagnostic| diagnostic.rule == *rule)
        .map(|diagnostic| format!("{}:{} {} | {}", diagnostic.path.display(), diagnostic.line, diagnostic.problem, diagnostic.fix.unwrap_or_default()))
        .collect()
}
