use std::path::Path;

use crate::support::with_source;
use ian_lint::rule::rs::no_self_import::diagnose;

#[test]
fn a_use_without_self_in_braces_passes() {
    let source = "\
use std::fmt;
use std::fmt::{Debug, Display};
use self::child::Inner;
use crate::app::*;
";
    assert!(with_source(Path::new("api/src/app.rs"), source, &[], diagnose).is_empty());
}

#[test]
fn self_in_the_braces_of_a_use_fails() {
    let source = "\
use std::fmt::{self, Debug};
use std::{io::{self as input, Read}, fs};

fn run() {
    use std::path::{self};
}
";
    let found = with_source(Path::new("api/src/app.rs"), source, &[], diagnose);
    let lines: Vec<_> = found.iter().map(|item| item.line).collect();
    assert_eq!(lines, [1, 2, 5]);
    assert_eq!(found[0].column, 16);
    assert_eq!(found[0].rule.id, "no-self-import");
    assert_eq!(found[0].problem, "The braces of this `use` contain `self`.");
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Import only the module.");
}
