use ian_lint::rule::fe_structure::unique_page_name;

use crate::support::check_sources;

#[test]
fn pages_with_different_names_and_util_folders_pass() {
    let errors = check_sources(
        unique_page_name::diagnose,
        &[
            ("src/page/Main/index.tsx", ""),
            ("src/page/login/Main/index.tsx", ""),
            ("src/page/user-layout/home/index.tsx", ""),
            ("src/page/user-layout/tool/cheque-tool/util/format.ts", ""),
            ("src/page/user-layout/tool/oala-report/util/format.ts", ""),
        ],
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn two_pages_with_the_same_name_fail() {
    let errors = check_sources(unique_page_name::diagnose, &[("src/page/order/detail/Main/index.tsx", ""), ("src/page/user/detail/Main/index.tsx", "")]);
    assert_eq!(
        errors,
        ["src/page/user/detail:1 The page `src/page/user/detail` has the same name `detail` as `src/page/order/detail`. | Rename one of the page folders so each page has its own name."]
    );
}

#[test]
fn a_page_named_main_clashes_with_the_root_page() {
    let errors = check_sources(unique_page_name::diagnose, &[("src/page/Main/index.tsx", ""), ("src/page/user/main/Main/index.tsx", "")]);
    assert_eq!(
        errors,
        ["src/page/user/main:1 The page `src/page/user/main` has the same name `main` as `src/page`. | Rename one of the page folders so each page has its own name."]
    );
}
