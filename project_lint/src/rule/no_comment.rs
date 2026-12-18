//! A checked file has no comment, with these exceptions:
//!
//! - `no-comment-ignore: <text> --<reason>`, where `<reason>` is one of `REASONS` and `<text>` is not empty.
//! - A comment that starts with `TODO`.
//! - A tool directive: one of `PERMITTED_STARTS`.
//!
//! This file has the check of the text of one comment. Each language has a `no_comment` rule file that gives its
//! comments to `violation`.
//!
//! `ian-project-lint-ignore` cannot stop this rule (`rule::check::check_file` runs it after `apply_inline_suppressions`): its reason is free
//! text, and the reason of a comment must be one of `REASONS`.

use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-comment",
    reason: Some("A comment that tells what the code does becomes false when the code changes, and it makes a defect look like a decision."),
};

pub const MARKER: &str = "no-comment-ignore:";
pub const REASONS: [&str; 5] = ["external-fact", "product-decision", "ui-behaviour", "business-rule", "architecture"];
const PERMITTED_STARTS: [&str; 7] = [
    "TODO",
    "biome-ignore",
    "@vitest-environment",
    "@ts-expect-error",
    "ian-project-lint-ignore",
    "stylelint-disable",
    "stylelint-enable",
];

/// The problem and the fix of a comment that is not permitted.
///
/// `text` is the comment without its delimiters.
/// `has_marker_form` tells that the comment has the form that the language permits for a `no-comment-ignore` comment,
/// and `form` shows that form, such as `// {}`.
pub fn violation(text: &str, has_marker_form: bool, form: &str) -> Option<(&'static str, String)> {
    let text = text.trim_start_matches(|c: char| c == '*' || c == '/' || c == '!' || c.is_whitespace()).trim_end();
    if PERMITTED_STARTS.iter().any(|start| text.starts_with(start)) {
        return None;
    }
    let reasons = REASONS.join("`, `");
    let example = form.replace("{}", &format!("{MARKER} <why> --<reason>"));
    let Some(rest) = text.strip_prefix(MARKER) else {
        let fix = format!(
            "Delete the comment. Make the code show its intent with a name, or move the fact to the spec. When the code must stay as it is for an outside cause, write `{example}` with a reason from `{reasons}`."
        );
        return Some(("A comment is not permitted.", fix));
    };
    if !has_marker_form {
        return Some(("A `no-comment-ignore` comment does not have the permitted form.", format!("Write it as `{example}`.")));
    }
    let reason = rest.rsplit_once("--").filter(|(why, _)| !why.trim().is_empty()).map(|(_, reason)| reason.trim());
    if reason.is_some_and(|reason| REASONS.contains(&reason)) {
        return None;
    }
    Some((
        "A `no-comment-ignore` comment has no text or no permitted reason.",
        format!("Write `{example}`, where `<reason>` is one of `{reasons}`."),
    ))
}
