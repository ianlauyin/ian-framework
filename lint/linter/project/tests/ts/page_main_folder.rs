use ian_lint::rule::ts::page_main_folder::diagnose;

use crate::support::check;

#[test]
fn a_component_in_main_and_a_file_that_is_not_a_component_pass() {
    let paths = [
        "src/page/Main/index.tsx",
        "src/page/Main/Router.tsx",
        "src/page/login/Main/index.tsx",
        "src/page/login/Main/Form/index.tsx",
        "src/page/login/Main.tsx",
        "src/page/login/context.ts",
        "src/page/login/util/format.ts",
        "src/component/Footer/index.tsx",
    ];
    for path in paths {
        let errors = check(path, diagnose, "");
        assert!(errors.is_empty(), "{path}: {errors:?}");
    }
}

#[test]
fn a_component_in_the_page_folder_fails() {
    assert_eq!(
        check("src/page/user-layout/home/index.tsx", diagnose, ""),
        [
            "1 The component file is not in the `Main` of the page `src/page/user-layout/home`. | Move the file to `src/page/user-layout/home/Main`. The component of the page is `Main/index.tsx` or `Main.tsx`."
        ]
    );
    assert_eq!(check("src/page/index.tsx", diagnose, "").len(), 1);
}

#[test]
fn a_component_in_a_different_folder_of_the_page_fails() {
    for path in ["src/page/login/Form/index.tsx", "src/page/login/Form.tsx", "src/page/login/util/Field.tsx"] {
        assert_eq!(check(path, diagnose, "").len(), 1, "{path}");
    }
}
