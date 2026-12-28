use ian_lint::rule::fe_structure::no_undeclared_custom_property;

use crate::support::FOOTER;
use crate::support::check_sources;

#[test]
fn each_used_custom_property_is_declared_in_a_css_file() {
    let tokens = ("src/style/tokens.css", "@property --depth { syntax: \"*\"; }\n:root { --space: 1px; }");
    let passes = ".g-footer { --own: 1px; margin: var(--space) var(--own); top: var(--depth); }";
    assert_eq!(check_sources(no_undeclared_custom_property::diagnose, &[tokens, (FOOTER, passes)]), Vec::<String>::new());

    let fails = ".g-footer {\n    margin: var(--spcae);\n}";
    assert_eq!(
        check_sources(no_undeclared_custom_property::diagnose, &[tokens, (FOOTER, fails)]),
        [format!(
            "{FOOTER}:2 No CSS file declares the custom property `--spcae`. | Correct the name, or declare the property in a CSS file. If the code sets its value, declare it with `@property`."
        )]
    );
}
