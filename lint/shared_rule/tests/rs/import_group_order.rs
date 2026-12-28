use std::path::Path;

use ian_lint_core::file::rs::RsFile;
use ian_lint_shared_rule::rs::import_group_order::diagnose;

#[test]
fn imports_in_import_order_pass() {
    let source = "\
use std::fmt;
use serde::Serialize;

use ian_framework_rs::auth::{SessionConfig, SessionStore};
use ian_framework_rs::Exception;

use crate::store::Store;

use super::child::Name;

pub use std::fmt::Debug;
pub use crate::store::Inner;
";
    assert!(diagnose(Path::new("src/name.rs"), &RsFile::parse(source).unwrap()).is_empty());
}

#[test]
fn imports_out_of_import_order_fail() {
    let source = "\
use super::child::Name;
use crate::store::Store;
use ian_framework_rs::Exception;
use std::fmt;
use super::child::Inner;
";
    let found = diagnose(Path::new("src/name.rs"), &RsFile::parse(source).unwrap());
    let lines: Vec<_> = found.iter().map(|item| item.line).collect();
    assert_eq!(lines, vec![2, 3, 4]);
    assert_eq!(found[0].rule.id, "import-group-order");
    assert_eq!(found[0].problem, "This `use` is out of import order.");
    assert_eq!(
        found[0].fix.as_deref().unwrap_or_default(),
        "Put the other crates first, then `ian_framework_rs::`, then `crate::`, then `super::`, `self::`, and the child modules."
    );
    assert!(found.iter().all(|item| item.problem == found[0].problem));
    assert!(found.iter().all(|item| item.fix.as_deref().unwrap_or_default() == found[0].fix.as_deref().unwrap_or_default()));
}

#[test]
fn a_framework_import_after_a_crate_import_fails() {
    let source = "\
use crate::store::Store;
use ian_framework_rs::Exception;
";
    let found = diagnose(Path::new("src/name.rs"), &RsFile::parse(source).unwrap());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 2);
}

#[test]
fn an_import_in_an_inline_module_is_checked() {
    let source = "\
mod inner {
    use crate::store::Store;
    use std::fmt;
}
";
    let found = diagnose(Path::new("src/name.rs"), &RsFile::parse(source).unwrap());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 3);
}

#[test]
fn a_child_module_import_is_in_the_super_group() {
    let source = "\
mod child;

use std::fmt;
use crate::store::Store;
use super::error::Code;
use child::Name;
use self::child::Inner;
";
    assert!(diagnose(Path::new("src/name.rs"), &RsFile::parse(source).unwrap()).is_empty());
}

#[test]
fn a_crate_import_after_a_child_module_import_fails() {
    let source = "\
mod child;

use child::Name;
use crate::store::Store;
";
    let found = diagnose(Path::new("src/name.rs"), &RsFile::parse(source).unwrap());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 4);
}
