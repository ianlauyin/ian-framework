use ian_lint::css::page_root_selector;

use crate::support::check;

#[test]
fn root_selector_is_the_name_of_the_page_and_the_component() {
    let cases = [
        ("src/page/login/Main/index.css", "#login-page"),
        ("src/page/login/index.css", "#login-page"),
        ("src/page/login/Main/Form/index.css", ".login-page-form"),
        ("src/page/login/Form/index.css", ".login-page-form"),
        ("src/page/login/Main/SignUpForm/NameField/index.css", ".login-page-sign-up-form-name-field"),
        ("src/page/user-layout/home/Main/index.css", "#user-layout-home-page"),
        ("src/page/user-layout/home/Main/Form/index.css", ".user-layout-home-page-form"),
        ("src/page/Main/index.css", "#main-page"),
        ("src/page/Main/Toast/index.css", ".main-page-toast"),
    ];
    for (path, name) in cases {
        assert!(check(path, page_root_selector::diagnose, &format!("{name} {{ .part {{}} }}")).is_empty(), "{path}");
        for (css, current) in [("\ndiv {}", "a tag selector"), ("\n#home-page {}", "`#home-page`"), ("\n.form {}", "`.form`")] {
            let errors = check(path, page_root_selector::diagnose, css);
            assert_eq!(errors.len(), 1, "{path}");
            assert!(errors[0].starts_with(&format!("{path}:2 The root selector is {current}, not `{name}`. | ")), "{}", errors[0]);
        }
    }
}

#[test]
fn file_with_no_root_selector_or_out_of_page_passes() {
    for (path, css) in [("src/page/login/Main/index.css", ""), ("src/component/Button/index.css", ".g-button {}"), ("src/index.css", "body {}")] {
        assert!(check(path, page_root_selector::diagnose, css).is_empty(), "{path}");
    }
}
