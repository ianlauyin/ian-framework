use std::path::Path;

use crate::support::with_source;
use ian_lint::rule::rs::no_framework_alias::diagnose;

#[test]
fn a_framework_import_with_no_alias_passes() {
    let source = "\
use ian_framework_rs::http::middleware;
use ian_framework_rs::exception::{Exception, Severity};
use ian_framework_rs::logging::Layer as _;
use axum::middleware as layers;
";
    assert!(with_source(Path::new("api/src/app.rs"), source, &[], diagnose).is_empty());
}

#[test]
fn a_framework_import_with_an_alias_fails() {
    let source = "\
use ian_framework_rs::http::middleware as framework_middleware;
use ian_framework_rs::exception::{Exception as Error, Severity};
";
    let found = with_source(Path::new("api/src/app.rs"), source, &[], diagnose);
    let lines: Vec<_> = found.iter().map(|item| item.line).collect();
    assert_eq!(lines, [1, 2]);
    assert_eq!(found[0].rule.id, "no-framework-alias");
    assert_eq!(found[0].problem, "This `use` gives an alias to an `ian_framework_rs` item.");
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Import the item with its name.");
}
