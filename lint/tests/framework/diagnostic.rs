use std::path::Path;

use ian_lint::diagnostic::Diagnostic;
use ian_lint::rule::Rule;
use ian_lint::rule::check::suppress;

fn diagnostic(line: u32, rule: &'static str) -> Diagnostic {
    Diagnostic::ian_lint(Path::new("a.css"), line, 1, Rule { id: rule, reason: Some("reason") }, "problem", "fix")
}

#[test]
fn ignore_comment_alone_on_its_line_stops_its_rule_on_the_next_line_only() {
    let source = "/* ian-lint-ignore global-prefix: reason */\n.a {}\n.b {}\n";
    let mut diagnostics = vec![
        diagnostic(1, "global-prefix"),
        diagnostic(2, "global-prefix"),
        diagnostic(2, "single-root-selector"),
        diagnostic(3, "global-prefix"),
    ];
    suppress(&mut diagnostics, source);
    let left: Vec<_> = diagnostics.into_iter().map(|d| (d.line, d.rule.id)).collect();
    assert_eq!(left, [(1, "global-prefix"), (2, "single-root-selector"), (3, "global-prefix")]);
}

#[test]
fn ignore_comment_after_code_stops_its_rule_on_its_own_line_only() {
    let source = ".a {} /* ian-lint-ignore global-prefix: reason */\n.b {}\n";
    let mut diagnostics = vec![diagnostic(1, "global-prefix"), diagnostic(1, "single-root-selector"), diagnostic(2, "global-prefix")];
    suppress(&mut diagnostics, source);
    let left: Vec<_> = diagnostics.into_iter().map(|d| (d.line, d.rule.id)).collect();
    assert_eq!(left, [(1, "single-root-selector"), (2, "global-prefix")]);
}

#[test]
fn ignore_comment_with_no_reason_stops_no_rule() {
    let mut diagnostics = vec![diagnostic(1, "global-prefix")];
    suppress(&mut diagnostics, ".a {} /* ian-lint-ignore global-prefix */\n");
    assert_eq!(diagnostics.len(), 1);
}

#[test]
fn ian_lint_diagnostic_has_the_fix_line() {
    let diagnostic = Diagnostic::ian_lint(
        Path::new("src/a.css"),
        2,
        1,
        Rule {
            id: "single-root-selector",
            reason: Some("reason"),
        },
        "`.b` is a second root selector.",
        "Nest it in `.a`.",
    );
    assert_eq!(
        diagnostic.render(false),
        "src/a.css:2:1 ian-lint/single-root-selector: `.b` is a second root selector.\n    fix: Nest it in `.a`."
    );
}
