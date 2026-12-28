use std::path::Path;

use ian_lint_core::file::rs::RsFile;
use ian_lint_shared_rule::rs::no_import_alias::diagnose;

#[test]
fn an_import_with_no_alias_passes() {
    let source = "\
use std::fmt::Write as _;
use axum::middleware;
use ian_framework_rs::exception::{Exception, Severity};
use crate::model::*;

fn run() {
    let _ = ian_framework_rs::http::middleware::layer();
}
";
    assert!(diagnose(Path::new("src/app.rs"), &RsFile::parse(source).unwrap()).is_empty());
}

#[test]
fn a_re_export_with_a_new_name_passes() {
    let source = "pub use crate::redis_get as get;\npub(crate) use crate::redis_set as set;\n";
    assert!(diagnose(Path::new("src/redis.rs"), &RsFile::parse(source).unwrap()).is_empty());
}

#[test]
fn an_import_with_an_alias_fails() {
    let source = "\
use axum::middleware as axum_middleware;
use ian_framework_rs::exception::{Exception as Error, Severity};
use ian_framework_rs as framework;
use {std::fs as std_fs};

fn run() {
    use tokio::fs as tokio_fs;
}
";
    let found = diagnose(Path::new("src/app.rs"), &RsFile::parse(source).unwrap());
    let lines: Vec<_> = found.iter().map(|item| item.line).collect();
    assert_eq!(lines, [1, 2, 3, 4, 7]);
    assert_eq!(found[0].rule.id, "no-import-alias");
    assert_eq!(found[0].problem, "This `use` gives an alias to an item.");
    assert_eq!(
        found[0].fix.as_deref().unwrap_or_default(),
        "Import the item with its name. If two items have the same name, do not import one of them: write its full path in the code."
    );
}
