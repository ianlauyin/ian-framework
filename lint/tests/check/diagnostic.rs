use std::path::Path;

use ian_lint::diagnostic::Diagnostic;
use ian_lint::rule::Rule;
use ian_lint::rule::check::suppress;

fn diagnostic(line: u32, rule: &'static str) -> Diagnostic {
    Diagnostic::new(
        Path::new("a.css"),
        line,
        1,
        Rule {
            id: rule,
            reason: "reason",
        },
        "problem",
        "fix",
    )
}

#[test]
fn an_ignore_comment_alone_on_its_line_stops_its_rule_on_the_next_line_only() {
    let source = "/* ian-lint-ignore css-class-prefix: reason */\n.a {}\n.b {}\n";
    let mut diagnostics = vec![
        diagnostic(1, "css-class-prefix"),
        diagnostic(2, "css-class-prefix"),
        diagnostic(2, "css-single-root"),
        diagnostic(3, "css-class-prefix"),
    ];
    suppress(&mut diagnostics, source);
    let left: Vec<_> = diagnostics
        .into_iter()
        .map(|d| (d.line, d.rule.id))
        .collect();
    assert_eq!(
        left,
        [
            (1, "css-class-prefix"),
            (2, "css-single-root"),
            (3, "css-class-prefix")
        ]
    );
}

#[test]
fn an_ignore_comment_after_code_stops_its_rule_on_its_own_line_only() {
    let source = ".a {} /* ian-lint-ignore css-class-prefix: reason */\n.b {}\n";
    let mut diagnostics = vec![
        diagnostic(1, "css-class-prefix"),
        diagnostic(1, "css-single-root"),
        diagnostic(2, "css-class-prefix"),
    ];
    suppress(&mut diagnostics, source);
    let left: Vec<_> = diagnostics
        .into_iter()
        .map(|d| (d.line, d.rule.id))
        .collect();
    assert_eq!(left, [(1, "css-single-root"), (2, "css-class-prefix")]);
}

#[test]
fn an_ignore_comment_with_no_reason_stops_no_rule() {
    let mut diagnostics = vec![diagnostic(1, "css-class-prefix")];
    suppress(
        &mut diagnostics,
        ".a {} /* ian-lint-ignore css-class-prefix */\n",
    );
    assert_eq!(diagnostics.len(), 1);
}

#[test]
fn a_diagnostic_has_the_fix_line() {
    let rule = Rule {
        id: "css-single-root",
        reason: "reason",
    };
    let diagnostic = Diagnostic::new(
        Path::new("src/a.css"),
        2,
        1,
        rule,
        "`.b` is a second root selector.",
        "Nest it in `.a`.",
    );
    assert_eq!(
        diagnostic.render(false),
        "src/a.css:2:1 ian-lint/css-single-root: `.b` is a second root selector.\n    fix: Nest it in `.a`."
    );
}
