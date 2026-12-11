use ian_lint::rule::css::global_prefix;

use crate::support::{BUTTON, FOOTER, check};

#[test]
fn global_prefix_applies_only_to_src_component() {
    assert!(check(BUTTON, &global_prefix::RULE, ".g-button { color: red; }").is_empty());
    assert!(check(FOOTER, &global_prefix::RULE, ".main-footer { color: red; }").is_empty());

    assert_eq!(check(BUTTON, &global_prefix::RULE, ".button { color: red; }").len(), 1);
    assert_eq!(check(BUTTON, &global_prefix::RULE, "#g-button { color: red; }").len(), 1);
    assert_eq!(check(BUTTON, &global_prefix::RULE, "div.g-button { color: red; }").len(), 1);
}

#[test]
fn ignore_comment_stops_the_rule_on_the_next_line() {
    let css = "/* ian-lint-ignore global-prefix: the library needs this name */\n.button { color: red; }";
    assert!(check(BUTTON, &global_prefix::RULE, css).is_empty());

    let other_rule_css = "/* ian-lint-ignore single-root-selector: a different rule */\n.button { color: red; }";
    assert_eq!(check(BUTTON, &global_prefix::RULE, other_rule_css).len(), 1);
}
