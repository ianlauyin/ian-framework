use std::path::Path;

use ian_lint::rule::rs::config_access::RULE;
use ian_lint::rule::rs::config_access::diagnose;
use ian_lint_core::file::rs::RsFile;

const FRAMEWORK: &str = "\
use ian_framework_rs::env;
use ian_framework_rs::config::{Config, load_config};
use ian_framework_rs::gcp::SecretManager;
use ian_framework_rs::gcp::secret_manager::SECRET_ID_INVALID;

fn load() {
    let _ = gcp::SecretManager::shared();
}
";

#[test]
fn std_env_in_each_file_fails() {
    for path in ["src/app.rs", "src/config.rs", "src/log_config.rs", "src/env.rs"] {
        let found = diagnose(Path::new(path), &RsFile::parse("use std::env;\n").unwrap());
        assert_eq!(found.len(), 1, "{path}");
        assert_eq!(found[0].rule, RULE);
        assert_eq!(found[0].problem, "`std::env` is used.");
    }
}

#[test]
fn a_framework_api_in_a_config_file_passes() {
    for path in ["src/config.rs", "src/log_config.rs"] {
        assert!(diagnose(Path::new(path), &RsFile::parse(FRAMEWORK).unwrap()).is_empty());
    }
}

#[test]
fn a_framework_api_in_each_other_file_fails() {
    for path in ["src/app.rs", "src/db/config.rs"] {
        let found = diagnose(Path::new(path), &RsFile::parse(FRAMEWORK).unwrap());
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, [1, 2, 3, 4, 7]);
        assert_eq!(found[1].problem, "`ian_framework_rs::config` is used outside `config.rs` and `log_config.rs`.");
    }
}

#[test]
fn a_different_import_passes() {
    let source = "use ian_framework_rs::gcp::storage::GcsClient;\nuse crate::config::Config;\nuse std::fs;\n";
    assert!(diagnose(Path::new("src/app.rs"), &RsFile::parse(source).unwrap()).is_empty());
}
