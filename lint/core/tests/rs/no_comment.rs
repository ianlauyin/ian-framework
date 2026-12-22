use ian_lint_core::lint::shared_rules::rs::no_comment;

use crate::support::check;

#[test]
fn permitted_comment_and_text_that_is_not_a_comment_pass() {
    let source = "\
// ian-lint-ignore --external-fact: PostgreSQL has a limit of 65,535 binds
// TODO: remove after the migration
// ian-lint-ignore --rule no-panic: the array has a fixed size
const URL: &str = \"https://example.com/a\"; // TODO: move to the config
const RAW: &str = r#\"a \" // b\"#;
const BYTES: &[u8] = br\"// c\";
fn run<'a>(text: &'a str) -> (&'a str, char, char, char) {
    (text, '/', '\\'', '\"')
}
";
    assert_eq!(check("src/a.rs", no_comment::diagnose, source), Vec::<String>::new());
}

#[test]
fn each_other_comment_fails() {
    let source = "\
//! The module.
/// Runs.
fn run() {} // runs
/* a /* nested */ block */
/// ian-lint-ignore --external-fact: a doc comment
// ian-lint-ignore --because: a free reason
#[cfg(test)]
mod test {
    // in a test
}
";
    let problems: Vec<_> = check("src/a.rs", no_comment::diagnose, source)
        .into_iter()
        .map(|error| error.split(" | ").next().unwrap().to_owned())
        .collect();
    assert_eq!(
        problems,
        [
            "1 A comment is not permitted.",
            "2 A comment is not permitted.",
            "3 A comment is not permitted.",
            "4 A comment is not permitted.",
            "5 An `ian-lint-ignore` comment does not have the permitted form.",
            "6 An `ian-lint-ignore` comment has no permitted reason.",
            "9 A comment is not permitted.",
        ]
    );
}
