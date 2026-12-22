use std::path::{Path, PathBuf};
use std::{env, fs, process};

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::File;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::check_lint;
use ian_lint_core::lint::rule::Rules;
use ian_lint_core::lint::shared_rules::asset::image_bytes::{self, MAX_BYTES};

const RULES: Rules = Rules {
    fe: &[],
    asset: &[image_bytes::diagnose],
    css: &[],
    rs: &[],
    ts: &[],
};

fn check(path: &str, bytes: u64) -> Vec<Diagnostic> {
    let files = FileTree {
        files: [(PathBuf::from(path), File::Image { bytes }.into())].into(),
    };
    check_lint(Path::new(""), &files, &[&RULES])
}

#[test]
fn image_at_the_limit_passes() {
    assert!(check("src/asset/a.png", MAX_BYTES).is_empty());
}

#[test]
fn image_over_the_limit_fails() {
    let diagnostics = check("src/asset/a.png", 541 * 1024);
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].rule, image_bytes::RULE);
    assert_eq!(diagnostics[0].problem, "This image is 541 KB, more than 200 KB.");
}

#[test]
fn image_not_below_src_or_public_passes() {
    assert!(check("tests/fixture/a.png", MAX_BYTES + 1).is_empty());
    assert_eq!(check("public/manifest-icon/icon-512.png", MAX_BYTES + 1).len(), 1);
}

#[test]
fn size_is_read_from_the_file() {
    let root = env::temp_dir().join(format!("image-bytes-root-{}", process::id()));
    let big = PathBuf::from("src/asset/big.png");
    let small = PathBuf::from("src/asset/small.png");
    for (path, bytes) in [(&big, MAX_BYTES + 1), (&small, 10)] {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, vec![0_u8; usize::try_from(bytes).unwrap()]).unwrap();
    }
    let errors = check_lint(Path::new(""), &FileTree::walk(&root, &root).unwrap(), &[&RULES]);
    let big_errors: Vec<_> = errors.iter().filter(|diagnostic| diagnostic.path == big).cloned().collect();
    fs::remove_dir_all(&root).unwrap();
    assert_eq!(big_errors.len(), 1);
    assert_eq!(big_errors[0].path, big);
    assert!(!errors.iter().any(|diagnostic| diagnostic.path == small));
}
