use std::path::Path;

use ian_lint_core::file::rs::RsFile;
use ian_lint_shared_rule::rs::test_mod_name_and_place::diagnose;

fn problems(path: &str, source: &str) -> Vec<(u32, String)> {
    let file = RsFile::parse(source).expect("the source is parsed");
    let found = diagnose(Path::new(path), &file);
    found.into_iter().map(|item| (item.line, item.problem)).collect()
}

#[test]
fn a_test_module_with_the_name_at_the_end_passes() {
    let source = "fn run() {}\n\n#[cfg(test)]\nmod test {\n    #[test]\n    fn runs() {}\n}\n";
    assert!(problems("src/app.rs", source).is_empty());
    assert!(problems("src/app.rs", "fn run() {}\n").is_empty());
}

#[test]
fn a_test_module_with_a_different_name_or_place_fails() {
    let source = "#[cfg(test)]\nmod tests {}\n\nfn run() {}\n";
    assert_eq!(
        problems("src/app.rs", source),
        [
            (2, "The test module has the name `tests`.".to_owned()),
            (2, "The test module is not the last item of the file.".to_owned()),
        ]
    );
}

#[test]
fn a_line_that_declares_the_test_folder_is_not_checked() {
    assert!(problems("src/main.rs", "#[cfg(test)]\nmod tests;\n\nfn main() {}\n").is_empty());
}
