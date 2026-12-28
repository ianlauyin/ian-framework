use ian_lint::rule::css::root_selector_name;

use crate::support::BUTTON;
use crate::support::check;

#[test]
fn root_selector_in_page_is_the_name_of_the_page_and_the_component() {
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
        assert!(check(path, root_selector_name::diagnose, &format!("{name} {{ .part {{}} }}")).is_empty(), "{path}");
        for (css, current) in [("\ndiv {}", "a tag selector"), ("\n#home-page {}", "`#home-page`"), ("\n.form {}", "`.form`")] {
            let errors = check(path, root_selector_name::diagnose, css);
            assert_eq!(errors.len(), 1, "{path}");
            assert!(errors[0].starts_with(&format!("{path}:2 The root selector is {current}, not `{name}`. | ")), "{}", errors[0]);
        }
    }
}

#[test]
fn file_with_no_root_selector_or_out_of_page_and_component_passes() {
    for (path, css) in [
        ("src/page/login/Main/index.css", ""),
        ("src/component/Button/index.css", ""),
        ("src/style/tokens.css", ".a {}"),
        ("src/index.css", "body {}"),
    ] {
        assert!(check(path, root_selector_name::diagnose, css).is_empty(), "{path}");
    }
}

#[test]
fn root_selector_in_component_is_a_global_class_name() {
    assert!(check(BUTTON, root_selector_name::diagnose, ".g-button { color: red; }").is_empty());
    for css in [".button {}", "#g-button {}", "div.g-button {}"] {
        let errors = check(BUTTON, root_selector_name::diagnose, css);
        assert_eq!(errors.len(), 1, "{css}");
        assert!(errors[0].contains("not a `g-` class name."), "{css}");
    }
}

#[test]
fn ignore_comment_stops_the_rule_on_the_next_line() {
    let css = "/* ian-lint-ignore --rule root-selector-name: the library needs this name */\n.button { color: red; }";
    assert!(check(BUTTON, root_selector_name::diagnose, css).is_empty());

    let other_rule_css = "/* ian-lint-ignore --rule single-root-selector: a different rule */\n.button { color: red; }";
    assert_eq!(check(BUTTON, root_selector_name::diagnose, other_rule_css).len(), 1);
}
