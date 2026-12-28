use std::path::Path;

use ian_lint_core::file::rs::RsFile;
use ian_lint_framework_rs::rule::rs::env_access::RULE;
use ian_lint_framework_rs::rule::rs::env_access::diagnose;

const SOURCE: &str = "\
use std::env;

fn load() {
    let _ = std::env::var(name());
}
";

#[test]
fn std_env_in_env_rs_and_in_tests_passes() {
    for path in ["src/env.rs", "tests/redis.rs", "tests/db/postgres.rs"] {
        assert!(diagnose(Path::new(path), &RsFile::parse(SOURCE).unwrap()).is_empty(), "{path}");
    }
}

#[test]
fn std_env_in_each_other_src_file_fails() {
    for path in ["src/app.rs", "src/config.rs", "src/gcp/env.rs"] {
        let found = diagnose(Path::new(path), &RsFile::parse(SOURCE).unwrap());
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, [1, 4]);
        assert!(found.iter().all(|item| item.rule == RULE));
    }
}

#[test]
fn the_env_helpers_in_each_file_pass() {
    let source = "use crate::env;\n\nfn load() {\n    let _ = env::optional(\"GOOGLE_CLOUD_PROJECT\");\n}\n";
    assert!(diagnose(Path::new("src/gcp/project.rs"), &RsFile::parse(source).unwrap()).is_empty());
}
