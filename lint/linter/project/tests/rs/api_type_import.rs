use std::path::Path;

use ian_lint::rule::rs::api_type_import::diagnose;
use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::RsFile;

fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
    diagnose(Path::new(path), &RsFile::parse(source).unwrap())
}

#[test]
fn a_type_from_a_relative_path_fails() {
    let source = "\
use super::Client;
use super::super::model::fund::Fund;
use self::part::{read, Part, plan::Plan};
use super::*;
";
    for path in ["src/router/api/client.rs", "src/router/api/team/member.rs", "src/shared_type/policy/life.rs"] {
        let found = diagnostics(path, source);
        let places: Vec<_> = found.iter().map(|item| (item.line, item.column)).collect();
        assert_eq!(places, [(1, 12), (2, 32), (3, 24), (3, 36), (4, 12)], "{path}");
        assert_eq!(found[0].rule.id, "api-type-import");
        assert_eq!(found[0].problem, "This `use` imports a type with a path that starts with `super`.");
        assert_eq!(found[2].problem, "This `use` imports a type with a path that starts with `self`.");
        assert_eq!(found[0].fix.as_deref(), Some("Import the type with its full path, which starts with `crate`."));
    }
}

#[test]
fn a_different_import_passes() {
    let source = "\
use axum::Json;
use crate::shared_type::client::Client;
use super::require_user;
use super::PAGE_SIZE;

#[cfg(test)]
mod test {
    use super::*;
    use super::Client;
}
";
    assert!(diagnostics("src/router/api/client.rs", source).is_empty());
}

#[test]
fn a_file_with_no_type_of_the_api_is_not_checked() {
    for path in ["src/router/api.rs", "src/model/client.rs", "src/router/upload.rs"] {
        assert!(diagnostics(path, "use super::Client;").is_empty(), "{path}");
    }
}
