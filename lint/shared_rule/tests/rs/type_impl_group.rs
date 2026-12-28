use std::path::Path;

use ian_lint_core::file::rs::RsFile;
use ian_lint_shared_rule::rs::type_impl_group::diagnose;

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
";
    assert!(diagnose(Path::new("src/tube.rs"), &RsFile::parse(source).unwrap()).is_empty());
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
    let found = diagnose(Path::new("src/tube.rs"), &RsFile::parse(source).unwrap());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 9);
    assert_eq!(found[0].rule.id, "type-impl-group");
    assert_eq!(found[0].problem, "The inherent impl of `Tube` comes after a trait impl.");
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Put the inherent impl before the trait impls.");
}

#[test]
fn an_impl_outside_the_group_of_its_definition_fails() {
    let source = "\
impl Tube {}

pub enum Tube {}

impl Tube {}

fn helper() {}

impl Clone for Tube {}

pub struct Ring;

struct Hidden;

impl Ring {}

fn other() {}

impl Hidden {}

impl Clone for String {}
";
    let found = diagnose(Path::new("src/tube.rs"), &RsFile::parse(source).unwrap());
    let problems: Vec<_> = found.iter().map(|diagnostic| (diagnostic.line, diagnostic.problem.as_str())).collect();
    assert_eq!(
        problems,
        [
            (1, "An impl of `Tube` is not in the group of its definition."),
            (9, "An impl of `Tube` is not in the group of its definition."),
            (15, "An impl of `Ring` is not in the group of its definition."),
            (19, "An impl of `Hidden` is not in the group of its definition."),
        ]
    );
}

#[test]
fn a_const_in_the_group_passes() {
    let source = "\
pub struct Tube;

const LENGTH: u32 = 1;

impl Tube {}

impl Clone for Tube {}
";
    assert!(diagnose(Path::new("src/tube.rs"), &RsFile::parse(source).unwrap()).is_empty());
}
