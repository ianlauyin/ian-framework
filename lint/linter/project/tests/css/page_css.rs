use ian_lint::css::page_css;

use crate::support::check;

#[test]
fn page_css_file_with_the_id_of_its_page_passes() {
    let cases = [
        ("src/page/login/Main/index.css", "#login-page {\n    .form {}\n}\n"),
        ("src/page/login/Main/Form/index.css", "#login-page .form {}\n"),
        ("src/page/user-layout/policy-review/client-detail/Main/Dialog/index.css", "#client-detail-page {}\n"),
        ("src/page/user-layout/home/index.css", "#home-page {}\n"),
        ("src/page/Main/Toast/index.css", "#main-page {}\n"),
        ("src/page/index.css", "#main-page {}\n"),
        ("src/page/login/Main/index.css", ""),
        ("src/component/Button/index.css", ".g-button {}\n"),
        ("src/index.css", "body {}\n"),
    ];
    for (path, css) in cases {
        assert!(check(path, page_css::diagnose, css).is_empty(), "{path}");
    }
}

#[test]
fn page_css_file_with_a_different_root_selector_fails() {
    let cases = [
        (
            "src/page/login/Main/Form/index.css",
            ".login-page-form {}\n",
            "1 The root selector is `.login-page-form`, not `#login-page`.",
        ),
        (
            "src/page/user-layout/home/index.css",
            "\n#user-layout-page {}\n",
            "2 The root selector is `#user-layout-page`, not `#home-page`.",
        ),
        ("src/page/Main/Toast/index.css", "div {}\n", "1 The root selector is a tag selector, not `#main-page`."),
    ];
    for (path, css, wanted) in cases {
        let errors = check(path, page_css::diagnose, css);
        assert_eq!(errors.len(), 1, "{path}");
        assert!(errors[0].starts_with(&format!("{path}:{wanted} | ")), "{}", errors[0]);
    }
}
