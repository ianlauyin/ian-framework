use ian_lint::rule::css::nested_selector;

use crate::support::{FOOTER, check};

#[test]
fn nested_selector_accepts_the_three_forms() {
    let css = "
.main-footer {
    > .a, + .b, ~ li, .c span, #d {
        color: red;
    }

    &, &.active, &:hover, &::before, &-suffix, &[open], & > .e, &:where(.f), &:is(.g, .h), & .j, & div {
        color: red;
    }

    @media (width <= 480px) {
        .i {
            color: red;
        }
    }
}

@keyframes main-footer-fade {
    from { opacity: 0; }
}
";
    assert!(check(FOOTER, &nested_selector::RULE, css).is_empty());
}

#[test]
fn nested_selector_reports_each_wrong_form() {
    let css = "
.main-footer {
    color: red;

    :hover, div, [type] {
        color: red;
    }

    &:where( & ) {
        color: red;
    }
}
";
    let errors = check(FOOTER, &nested_selector::RULE, css);
    assert_eq!(errors.len(), 4, "{errors:#?}");
    assert!(errors[0].contains(":5 ") && errors[0].contains("Add `&` before the `:`."));
    assert!(errors[1].contains("Add `> ` before it for a child"));
    assert!(errors[2].contains("Add `> ` before it for a child"));
    assert!(errors[3].contains(":9 ") && errors[3].contains("Write `&`."));
}

#[test]
fn top_level_selector_is_not_a_nested_selector() {
    assert!(check(FOOTER, &nested_selector::RULE, "div { color: red; }").is_empty());
}
