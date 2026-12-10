use std::path::Path;

use crate::source::with_source;
use ian_lint::rule::rs::impl_order::diagnose;

#[test]
fn an_inherent_impl_before_a_trait_impl_passes() {
    let source = "\
pub struct Tube;

impl Tube {
    fn new() -> Self {
        Self
    }
}

impl std::fmt::Debug for Tube {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(\"tube\")
    }
}

impl std::fmt::Display for Tube {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(\"tube\")
    }
}

struct Hidden;

impl std::fmt::Debug for Hidden {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(\"hidden\")
    }
}

impl Hidden {
    fn new() -> Self {
        Self
    }
}
";
    assert!(with_source(Path::new("api/src/tube.rs"), source, &[], diagnose).is_empty());
}

#[test]
fn an_inherent_impl_after_a_trait_impl_fails() {
    let source = "\
pub struct Tube;

impl std::fmt::Debug for Tube {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(\"tube\")
    }
}

impl Tube {
    fn new() -> Self {
        Self
    }
}
";
    let found = with_source(Path::new("api/src/tube.rs"), source, &[], diagnose);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 9);
    assert_eq!(found[0].rule.id, "impl-order");
    assert_eq!(
        found[0].problem,
        "The inherent impl of `Tube` comes after a trait impl."
    );
    assert_eq!(
        found[0].fix,
        "Put the inherent impl before the trait impls."
    );
}
