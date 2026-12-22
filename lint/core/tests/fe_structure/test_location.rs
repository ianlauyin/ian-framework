use ian_lint_core::lint::shared_rules::fe_structure::test_location;

use crate::support::check;

#[test]
fn in_the_test_folder_passes() {
    let paths = ["src/util/format.ts", "src/index.tsx", "tests/util/format.test.ts", "tests/index.test.tsx"];
    assert!(check(test_location::diagnose, &paths).is_empty());
}

#[test]
fn in_src_fails() {
    let paths = ["src/util/format.ts", "src/util/format.test.ts", "src/tests/format.spec.tsx"];
    let errors = check(test_location::diagnose, &paths);
    assert_eq!(errors.len(), 2);
    assert!(errors[0].starts_with("src/tests/format.spec.tsx This test is not in the `tests/` folder next to `src/`."));
    assert!(errors[1].starts_with("src/util/format.test.ts "));
}

#[test]
fn folder_path_that_is_not_in_src_fails() {
    let paths = ["src/util/format.ts", "tests/helper/format.test.ts"];
    let errors = check(test_location::diagnose, &paths);
    assert_eq!(errors.len(), 1);
    assert!(errors[0].starts_with("tests/helper/format.test.ts This test has no source folder: `src/helper` does not exist."));
}
