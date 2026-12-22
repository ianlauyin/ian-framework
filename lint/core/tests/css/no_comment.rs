use ian_lint_core::lint::shared_rules::css::no_comment;

use crate::support::{FOOTER, check};

#[test]
fn permitted_comment_passes() {
    let css = "
/* ian-lint-ignore --external-fact: Safari needs the prefix */
/* stylelint-disable-next-line color-named -- the reason */
.a { content: \"/* text */\"; }
";
    assert!(check(FOOTER, no_comment::diagnose, css).is_empty());
}

#[test]
fn each_other_comment_fails() {
    let css = ".a {\n    /* the title */\n    color: #fff; /* ian-lint-ignore: white */\n}\n";
    let errors = check(FOOTER, no_comment::diagnose, css);
    assert_eq!(errors.len(), 2);
    assert!(errors[0].starts_with(&format!(
        "{FOOTER}:2 A comment is not permitted. | Delete the comment. If the code cannot show a necessary fact, write `/* ian-lint-ignore --<reason>: <why> */`."
    )));
    assert!(errors[1].starts_with(&format!("{FOOTER}:3 An `ian-lint-ignore` comment has no permitted reason.")));
}

#[test]
fn file_that_is_not_in_src_passes() {
    assert!(check("public/a.css", no_comment::diagnose, "/* the title */").is_empty());
}
