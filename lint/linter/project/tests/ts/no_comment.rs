use ian_lint::rule::ts::no_comment;

use crate::support::COMPONENT;
use crate::support::UTIL;
use crate::support::check;

#[test]
fn comment_fails() {
    let source = "// The total of the bets.\nconst a = 1;\n/** A doc comment. */\nconst b = 2;\nconst c = 3; /* inline */";
    let errors = check(UTIL, no_comment::diagnose, source);
    assert_eq!(errors.len(), 3);
    assert!(errors[0].starts_with("1 A comment is not permitted."));
    assert!(errors[1].starts_with("3 "));
    assert!(errors[2].starts_with("5 "));
    assert!(errors[0].contains("`rule`, `external-fact`, `product-decision`, `ui-behaviour`, `business-rule`, `architecture`"));
}

#[test]
fn jsx_comment_fails() {
    let source = "export function Footer() {\n  return <div>{/* The footer. */}</div>;\n}";
    let errors = check(COMPONENT, no_comment::diagnose, source);
    assert_eq!(errors.len(), 1);
    assert!(errors[0].contains("`{/* ian-lint-ignore --<reason>: <why> */}`"));
}

#[test]
fn ignore_comment_with_permitted_reason_passes() {
    let source = "// ian-lint-ignore --external-fact: Safari 17 drops the first event, WebKit bug 12345\nconst a = 1;\n// ian-lint-ignore --product-decision: the product team decided this order, UB6-926\n// ian-lint-ignore --ui-behaviour: a press keeps the focus in the input\n// ian-lint-ignore --business-rule: 返点 = 总返奖率 − 系列 / 2000\n// ian-lint-ignore --architecture: the page reads this object from its context\n// ian-lint-ignore --rule top-level-name-case: the server reads this name\nconst b = 2;";
    assert!(check(UTIL, no_comment::diagnose, source).is_empty());
}

#[test]
fn ignore_comment_without_permitted_reason_fails() {
    let no_reason = [
        "// ian-lint-ignore --readability: the code is easier to read\nconst a = 1;",
        "// ian-lint-ignore --security: keep the token out of the URL\nconst a = 1;",
        "// ian-lint-ignore: the reason is missing\nconst a = 1;",
        "// ian-lint-ignore top-level-name-case: the old form\nconst a = 1;",
        "// ian-lint-ignore --external-fact top-level-name-case: a rule id without the rule reason\nconst a = 1;",
    ];
    for source in no_reason {
        let errors = check(UTIL, no_comment::diagnose, source);
        assert_eq!(errors.len(), 1, "{source}");
        assert!(errors[0].starts_with("1 An `ian-lint-ignore` comment has no permitted reason."), "{source}");
    }
    let no_rule_id = check(UTIL, no_comment::diagnose, "// ian-lint-ignore --rule: the server reads this name\nconst a = 1;");
    assert!(no_rule_id[0].starts_with("1 A `--rule` reason has no rule id."));
    let no_why = check(UTIL, no_comment::diagnose, "// ian-lint-ignore --architecture:\nconst a = 1;");
    assert!(no_why[0].starts_with("1 An `ian-lint-ignore` comment has no `<why>` text."));
    let block = check(UTIL, no_comment::diagnose, "/* ian-lint-ignore --external-fact: a Safari fact */\nconst a = 1;");
    assert!(block[0].starts_with("1 An `ian-lint-ignore` comment does not have the permitted form."));
}

#[test]
fn todo_and_tool_directive_pass() {
    let source = "// TODO: remove after the server release\n// biome-ignore lint/style/noNonNullAssertion: the list is not empty\nconst a = 1;";
    assert!(check(UTIL, no_comment::diagnose, source).is_empty());
}

#[test]
fn rule_reason_stops_the_rule_on_the_next_line() {
    let source = "// ian-lint-ignore --rule no-comment: a free reason\n// The total.\nconst a = 1;";
    assert!(check(UTIL, no_comment::diagnose, source).is_empty());
}

#[test]
fn file_that_is_not_in_src_passes() {
    let source = "// The total of the bets.\nconst a = 1;";
    assert_eq!(check(UTIL, no_comment::diagnose, source).len(), 1);
    assert!(check("tests/util/clone.ts", no_comment::diagnose, source).is_empty());
}

#[test]
fn ignore_comment_between_jsx_tags_passes() {
    let source = "export function Footer() {\n  return (\n    <div>\n      {/* ian-lint-ignore --external-fact: the server sends the searched account first */}\n      <span />\n    </div>\n  );\n}";
    assert!(check(COMPONENT, no_comment::diagnose, source).is_empty());
}
