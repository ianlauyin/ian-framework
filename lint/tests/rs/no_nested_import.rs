use std::path::Path;

use crate::support::with_source;
use ian_lint::rule::rs::no_nested_import::diagnose;

#[test]
fn an_import_with_only_names_in_braces_passes() {
    let source = "\
use ian_framework_rs::SessionConfig;
use ian_framework_rs::auth::{SessionConfig as Config, SessionStore};
use std::fmt::*;
";
    assert!(with_source(Path::new("api/src/name.rs"), source, &[], diagnose).is_empty());
}

#[test]
fn an_import_with_a_nested_path_fails() {
    let source = "\
use ian_framework_rs::{auth::{SessionConfig, SessionStore}};
use std::{fmt, path::Path};
use {std::fmt::Debug};

fn sample() {
    use std::{fs::File};
}
";
    let found = with_source(Path::new("api/src/name.rs"), source, &[], diagnose);
    let lines: Vec<_> = found.iter().map(|item| item.line).collect();
    assert_eq!(lines, vec![1, 2, 3, 6]);
    assert_eq!(found[0].rule.id, "no-nested-import");
    assert_eq!(found[0].problem, "The braces of this `use` contain a path or braces.");
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Write one `use` for each path. Put only names in the braces.");
    assert!(found.iter().all(|item| item.problem == found[0].problem));
    assert!(found.iter().all(|item| item.fix.as_deref().unwrap_or_default() == found[0].fix.as_deref().unwrap_or_default()));
}
