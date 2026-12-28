use ian_lint::rule::css::single_root_selector;

use crate::support::FOOTER;
use crate::support::check as check_file;

/// The line and the problem of each error.
fn check(source: &str) -> Vec<(u32, String)> {
    check_file(FOOTER, single_root_selector::diagnose, source)
        .into_iter()
        .map(|error| {
            let (line, problem) = error.strip_prefix(&format!("{FOOTER}:")).and_then(|rest| rest.split_once(' ')).expect("the error has a line");
            (line.parse().expect("the line is a number"), problem.to_owned())
        })
        .collect()
}

#[test]
fn one_root_selector_passes() {
    let source = "
#main-footer {
    display: flex;

    > .contact {
        color: red;
    }
}
";
    assert!(check(source).is_empty());
}

#[test]
fn media_block_in_root_selector_passes() {
    let source = "
.main-footer {
    display: flex;

    @media (width <= 480px) {
        display: block;
    }
}

@keyframes main-footer-fade {
    from { opacity: 0; }
    to { opacity: 1; }
}
";
    assert!(check(source).is_empty());
}

#[test]
fn root_selector_in_top_level_media_block_fails() {
    let source = "
.main-footer {
    display: flex;
}

@media (width <= 480px) {
    .main-footer {
        display: block;
    }
}
";
    let errors = check(source);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].0, 7);
    assert!(errors[0].1.contains("starts with `.main-footer`, but it is not in the root block"));
}

#[test]
fn second_root_selector_fails() {
    let source = "
#main-footer {
    display: flex;
}

.main-footer-text {
    color: red;
}
";
    let errors = check(source);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].0, 6);
    assert!(errors[0].1.contains("`.main-footer-text` is a second root selector"));
}

#[test]
fn selector_list_fails() {
    let errors = check(".main-footer, .main-header { display: flex; }");
    assert_eq!(errors.len(), 1);
    assert!(errors[0].1.contains("`.main-header`"));
}

#[test]
fn different_selector_in_media_block_fails() {
    let source = "
.main-footer {
    display: flex;
}

@media (width <= 480px) {
    .main-header {
        display: block;
    }
}
";
    let errors = check(source);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].0, 7);
}

#[test]
fn top_level_is_or_where_fails_one_time() {
    for source in [
        ":is(:root, .g-light) { color: red; }",
        ":where(.a, .b) { color: red; }",
        "@media print { :is(.a) { color: red; } }",
        ".a {}\n:is(.a, .b) {}",
    ] {
        let errors = check(source);
        assert_eq!(errors.len(), 1, "{source}");
        assert!(errors[0].1.starts_with("A top-level selector starts with `:is()` or `:where()`."), "{source}");
    }
    assert!(check(".a { &:is(td) { color: red; } }").is_empty());
}

#[test]
fn global_css_is_not_checked() {
    assert!(check_file("src/index.css", single_root_selector::diagnose, ":where(ul, ol) { margin: 0; }").is_empty());
    let source = "html { margin: 0; } body { margin: 0; }";
    assert!(check_file("src/index.css", single_root_selector::diagnose, source).is_empty());
    assert_eq!(check_file("src/style/global.css", single_root_selector::diagnose, source).len(), 1);
}
