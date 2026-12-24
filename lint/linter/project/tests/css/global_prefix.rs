use ian_lint::css::global_prefix;

use crate::support::BUTTON;
use crate::support::FOOTER;
use crate::support::check;

#[test]
fn global_prefix_applies_only_to_src_component() {
    assert!(check(BUTTON, global_prefix::diagnose, ".g-button { color: red; }").is_empty());
    assert!(check(FOOTER, global_prefix::diagnose, ".main-footer { color: red; }").is_empty());

    assert_eq!(check(BUTTON, global_prefix::diagnose, ".button { color: red; }").len(), 1);
    assert_eq!(check(BUTTON, global_prefix::diagnose, "#g-button { color: red; }").len(), 1);
    assert_eq!(check(BUTTON, global_prefix::diagnose, "div.g-button { color: red; }").len(), 1);
}

#[test]
fn ignore_comment_stops_the_rule_on_the_next_line() {
    let css = "/* ian-lint-ignore --rule global-prefix: the library needs this name */\n.button { color: red; }";
    assert!(check(BUTTON, global_prefix::diagnose, css).is_empty());

    let other_rule_css = "/* ian-lint-ignore --rule single-root-selector: a different rule */\n.button { color: red; }";
    assert_eq!(check(BUTTON, global_prefix::diagnose, other_rule_css).len(), 1);
}
