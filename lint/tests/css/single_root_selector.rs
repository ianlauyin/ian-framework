use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU32, Ordering};

use ian_lint::config::Ruleset;
use ian_lint::file::File;
use ian_lint::rule::check::check_file;
use ian_lint::rule::css::single_root_selector::RULE;

fn check(source: &str) -> Vec<(u32, String)> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let path = "src/module/main/Footer/index.css";
    let root = env::temp_dir().join(format!("ian-lint-root-{}-{}", process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let path = Path::new(path);
    let srcs = [PathBuf::from("src")];
    fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
    fs::write(root.join(path), source).unwrap();
    let file = File::read(&root, path, &srcs, &[]).unwrap().unwrap();
    let checked = check_file(path, &file, &srcs, Ruleset::Project);
    fs::remove_dir_all(&root).unwrap();
    checked
        .into_iter()
        .filter(|diagnostic| diagnostic.rule == RULE)
        .map(|diagnostic| (diagnostic.line, diagnostic.problem))
        .collect()
}

#[test]
fn one_root_selector_passes() {
    let source = "
#main-footer {
    display: flex;

    > .contact {
        color: red;
    }
}
";
    assert!(check(source).is_empty());
}

#[test]
fn root_selector_in_media_block_passes() {
    let source = "
.main-footer {
    display: flex;
}

@media (width <= 480px) {
    .main-footer {
        display: block;
    }
}

@keyframes main-footer-fade {
    from { opacity: 0; }
    to { opacity: 1; }
}
";
    assert!(check(source).is_empty());
}

#[test]
fn second_root_selector_fails() {
    let source = "
#main-footer {
    display: flex;
}

.main-footer-text {
    color: red;
}
";
    let errors = check(source);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].0, 6);
    assert!(errors[0].1.contains("`.main-footer-text` is a second root selector"));
    assert!(errors[0].1.contains("`#main-footer`"));
}

#[test]
fn selector_list_fails() {
    let errors = check(".main-footer, .main-header { display: flex; }");
    assert_eq!(errors.len(), 1);
    assert!(errors[0].1.contains("`.main-header`"));
}

#[test]
fn different_selector_in_media_block_fails() {
    let source = "
.main-footer {
    display: flex;
}

@media (width <= 480px) {
    .main-header {
        display: block;
    }
}
";
    let errors = check(source);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].0, 7);
}
