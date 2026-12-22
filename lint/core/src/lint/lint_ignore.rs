use crate::diagnostic::Diagnostic;

/// The id of the rule that checks the comments. An ignore comment cannot stop it.
pub const NO_COMMENT: &str = "no-comment";

/// The form of a comment that a language permits for a lint ignore comment.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// `// text` in TypeScript and in Rust.
    Line,
    /// `{/* text */}` between JSX tags.
    Jsx,
    /// `/* text */` in CSS.
    Block,
}

/// A lint ignore comment: `// ian-lint-ignore --<reason>: <why>`, or `--rule <rule-id>` as the reason.
///
/// A reason or a `<why>` that the comment does not have is empty.
pub struct LintIgnore<'a> {
    pub reason: &'a str,
    pub rule_id: Option<&'a str>,
    pub why: &'a str,
}

impl<'a> LintIgnore<'a> {
    pub const MARKER: &'static str = "ian-lint-ignore";
    pub const REASONS: [&'static str; 6] = ["rule", "external-fact", "product-decision", "ui-behaviour", "business-rule", "architecture"];

    /// `text` is the text after the marker.
    pub fn parse(text: &'a str) -> Self {
        let (head, why) = text.split_once(':').unwrap_or((text, ""));
        let head = head.trim().strip_prefix("--").unwrap_or_default();
        let (reason, rule_id) = head.split_once(' ').map_or((head, None), |(reason, rule_id)| (reason, Some(rule_id.trim())));
        Self { reason, rule_id, why: why.trim() }
    }

    /// The comment in `form`, for a fix message.
    pub fn form(form: Form) -> String {
        let marker = Self::MARKER;
        match form {
            Form::Line => format!("// {marker} --<reason>: <why>"),
            Form::Jsx => format!("{{/* {marker} --<reason>: <why> */}}"),
            Form::Block => format!("/* {marker} --<reason>: <why> */"),
        }
    }

    /// The problem and the fix of a comment that the `no-comment` rule does not permit. `has_form` tells that the
    /// comment has the form `form`, which is the form that its place permits.
    pub fn violation(self, form: Form, has_form: bool) -> Option<(&'static str, String)> {
        let form = Self::form(form);
        let permitted_reasons = Self::REASONS.join("`, `");
        Some(match self {
            _ if !has_form => ("An `ian-lint-ignore` comment does not have the permitted form.", format!("Write `{form}`.")),
            Self { reason: "rule", rule_id: None, .. } => (
                "A `--rule` reason has no rule id.",
                "Write `--rule <rule-id>:` with the id of the rule that the comment stops.".to_owned(),
            ),
            Self { reason, rule_id, .. } if !Self::REASONS.contains(&reason) || (reason != "rule" && rule_id.is_some()) => (
                "An `ian-lint-ignore` comment has no permitted reason.",
                format!("Write `{form}`. `<reason>` is one of `{permitted_reasons}`."),
            ),
            Self { why: "", .. } => ("An `ian-lint-ignore` comment has no `<why>` text.", format!("Write the fact after the `:`: `{form}`.")),
            _ => return None,
        })
    }
}

/// The diagnostics that no `--rule` ignore comment in `source` stops.
///
/// A comment after code stops the rule on its own line. A comment that is alone on its line stops it on the next line.
pub fn filter_diagnostics(diagnostics: Vec<Diagnostic>, source: &str) -> Vec<Diagnostic> {
    if !source.contains(LintIgnore::MARKER) {
        return diagnostics;
    }
    let mut ignores: Vec<(u32, &str)> = Vec::new();
    for (index, text) in source.lines().enumerate() {
        let Some((before_marker, after_marker)) = text.split_once(LintIgnore::MARKER) else { continue };
        let lint_ignore = LintIgnore::parse(after_marker);
        if let Some(rule_id) = lint_ignore.rule_id
            && lint_ignore.reason == "rule"
            && !lint_ignore.why.is_empty()
        {
            let comment_is_alone = matches!(before_marker.trim(), "//" | "/*" | "{/*");
            let line = index as u32 + 1;
            ignores.push((if comment_is_alone { line + 1 } else { line }, rule_id));
        }
    }
    diagnostics
        .into_iter()
        .filter(|diagnostic| diagnostic.rule.id == NO_COMMENT || !ignores.iter().any(|&(line, rule_id)| line == diagnostic.line && rule_id == diagnostic.rule.id))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::filter_diagnostics;
    use crate::diagnostic::Diagnostic;
    use crate::lint::rule::Rule;

    /// The line and the rule id of each diagnostic that `source` does not stop.
    fn left(source: &str, diagnostics: &[(u32, &'static str)]) -> Vec<(u32, &'static str)> {
        let diagnostics = diagnostics
            .iter()
            .map(|&(line, id)| Diagnostic::ian_lint(Path::new("a.css"), line, 1, Rule { id, reason: None }, "problem", "fix"))
            .collect();
        filter_diagnostics(diagnostics, source).into_iter().map(|diagnostic| (diagnostic.line, diagnostic.rule.id)).collect()
    }

    #[test]
    fn ignore_comment_alone_on_its_line_stops_its_rule_on_the_next_line_only() {
        let source = "/* ian-lint-ignore --rule global-prefix: reason */\n.a {}\n.b {}\n";
        let diagnostics = [(1, "global-prefix"), (2, "global-prefix"), (2, "single-root-selector"), (3, "global-prefix")];
        assert_eq!(left(source, &diagnostics), [(1, "global-prefix"), (2, "single-root-selector"), (3, "global-prefix")]);
    }

    #[test]
    fn ignore_comment_after_code_stops_its_rule_on_its_own_line_only() {
        let source = ".a {} /* ian-lint-ignore --rule global-prefix: reason */\n.b {}\n";
        let diagnostics = [(1, "global-prefix"), (1, "single-root-selector"), (2, "global-prefix")];
        assert_eq!(left(source, &diagnostics), [(1, "single-root-selector"), (2, "global-prefix")]);
    }

    #[test]
    fn line_comment_and_jsx_comment_alone_on_their_line_stop_the_next_line() {
        let source = "// ian-lint-ignore --rule const-name: reason\nconst a = 1;\n    {/* ian-lint-ignore --rule jsx-prop-read: reason */}\n    {props.children}\n";
        let diagnostics = [(1, "const-name"), (2, "const-name"), (3, "jsx-prop-read"), (4, "jsx-prop-read")];
        assert_eq!(left(source, &diagnostics), [(1, "const-name"), (3, "jsx-prop-read")]);
    }

    #[test]
    fn ignore_comment_with_a_different_reason_or_without_a_colon_stops_nothing() {
        let source = "const a = 1; // ian-lint-ignore --external-fact: the server reads this name\nconst b = 1; // ian-lint-ignore --rule const-name\n";
        assert_eq!(left(source, &[(1, "const-name"), (2, "const-name")]), [(1, "const-name"), (2, "const-name")]);
    }

    #[test]
    fn ignore_comment_does_not_stop_no_comment() {
        let source = "const a = 1; // ian-lint-ignore --rule no-comment: reason\n";
        assert_eq!(left(source, &[(1, "no-comment")]), [(1, "no-comment")]);
    }
}
