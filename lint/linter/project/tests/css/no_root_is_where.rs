use ian_lint::css::no_root_is_where;

use crate::support::FOOTER;
use crate::support::check;

#[test]
fn top_level_is_or_where_fails() {
    for source in [":is(:root, .g-light) { color: red; }", ":where(.a, .b) { color: red; }", "@media print { :is(.a) { color: red; } }"] {
        assert_eq!(check(FOOTER, no_root_is_where::diagnose, source).len(), 1, "{source}");
    }
}

#[test]
fn nested_is_and_global_css_pass() {
    assert!(check(FOOTER, no_root_is_where::diagnose, ".a { &:is(td) { color: red; } }").is_empty());
    assert!(check("src/index.css", no_root_is_where::diagnose, ":where(ul, ol) { margin: 0; }").is_empty());
}
