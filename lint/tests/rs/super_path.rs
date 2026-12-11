use std::path::Path;

use crate::support::with_source;
use ian_lint::rule::rs::super_path::diagnose;

#[test]
fn a_crate_path_passes() {
    let source = "\
use super::child::Name;
use crate::child::Name;

fn sample() {
    let _ = \"super::super::Name\";
    super::child();
}
";
    assert!(with_source(Path::new("api/src/child.rs"), source, &[], diagnose).is_empty());
}

#[test]
fn a_super_super_path_fails() {
    let source = "\
use super::super::Name;

fn sample() {
    super::super::child();
}
";
    let found = with_source(Path::new("api/src/child.rs"), source, &[], diagnose);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].line, 1);
    assert_eq!(found[0].rule.id, "super-path");
    assert_eq!(found[0].problem, "The path uses `super::super`.");
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Use a `crate::` path.");
    assert_eq!(found[1].line, 4);
    assert!(found.iter().all(|item| item.problem == found[0].problem));
    assert!(found.iter().all(|item| item.fix.as_deref().unwrap_or_default() == found[0].fix.as_deref().unwrap_or_default()));
}

#[test]
fn a_super_super_path_in_a_macro_call_fails() {
    let source = "\
fn sample() {
    assert!(super::super::child());
}
";
    let found = with_source(Path::new("api/src/child.rs"), source, &[], diagnose);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 2);
}
