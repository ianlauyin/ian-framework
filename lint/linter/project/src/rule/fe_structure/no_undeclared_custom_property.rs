use std::collections::BTreeSet;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-undeclared-custom-property",
    reason: Some("The browser gives no error for a `var()` with a wrong name: the style is only lost."),
};

pub fn diagnose(files: &FileTree) -> Vec<Diagnostic> {
    let css_files = || files.files().filter_map(|(path, file)| Some((path, file.css()?)));
    let declared: BTreeSet<&String> = css_files().flat_map(|(_, css)| &css.declared_properties).collect();
    let mut diagnostics = Vec::new();
    for (path, css) in css_files() {
        for used in &css.used_properties {
            if declared.contains(&used.name) {
                continue;
            }
            let problem = format!("No CSS file declares the custom property `{}`.", used.name);
            let fix = "Correct the name, or declare the property in a CSS file. If the code sets its value, declare it with `@property`.";
            diagnostics.push(Diagnostic::ian_lint(path, used.line, used.column, RULE, problem, fix));
        }
    }
    diagnostics
}
