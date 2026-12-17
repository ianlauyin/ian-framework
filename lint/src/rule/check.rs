use std::path::{Path, PathBuf};

use crate::config::Ruleset;
use crate::diagnostic::Diagnostic;
use crate::file::File;
use crate::rule::project;
use crate::rule::shared::{css, rs, ts};

/// A comment with this text and a rule id stops that rule on one line.
///
/// A comment after code stops the rule on its own line. A comment that is alone on its line stops it on the next line.
/// Example: `// ian-lint-ignore no-panic: the reason`.
pub const IGNORE_MARKER: &str = "ian-lint-ignore";

/// `srcs` has the src folders of the side of the file.
pub fn check_file(path: &Path, file: &File, srcs: &[PathBuf], ruleset: Ruleset) -> Vec<Diagnostic> {
    let (mut diagnostics, source, comments): (Vec<Diagnostic>, &str, Vec<Diagnostic>) = match file {
        File::Css { source, css } => (css::RULES.iter().flat_map(|diagnose| diagnose(path, css, srcs)).collect(), source, css::no_comment::diagnose(path, css)),
        File::Rs { source, rs } => {
            let rules = match ruleset {
                Ruleset::Framework => &rs::FRAMEWORK_RULES[..],
                Ruleset::Project => &rs::PROJECT_RULES[..],
            };
            (rules.iter().flat_map(|diagnose| diagnose(path, rs, srcs)).collect(), source, rs::no_comment::diagnose(path, rs))
        }
        File::Ts { source, ts } => {
            let project_rules = match ruleset {
                Ruleset::Framework => &[][..],
                Ruleset::Project => &project::ts::RULES[..],
            };
            let rules = ts::RULES.iter().chain(project_rules);
            (rules.flat_map(|diagnose| diagnose(path, ts, srcs)).collect(), source, ts::no_comment::diagnose(path, ts))
        }
    };
    suppress(&mut diagnostics, source);
    // An ignore comment cannot stop `no-comment`: its reason is free text.
    diagnostics.extend(comments);
    diagnostics
}

/// Removes the diagnostics that an ignore comment in `source` stops.
pub fn suppress(diagnostics: &mut Vec<Diagnostic>, source: &str) {
    if !source.contains(IGNORE_MARKER) {
        return;
    }
    let mut ignores: Vec<(u32, &str)> = Vec::new();
    for (index, text) in source.lines().enumerate() {
        let mut parts = text.split(IGNORE_MARKER);
        let before_marker = parts.next().unwrap_or_default().trim();
        let comment_is_alone = matches!(before_marker, "//" | "/*" | "{/*");
        let line = index as u32 + 1;
        let ignored_line = if comment_is_alone { line + 1 } else { line };
        for after_marker in parts {
            if let Some((rule_id, _reason)) = after_marker.split_once(':') {
                ignores.push((ignored_line, rule_id.trim()));
            }
        }
    }
    diagnostics.retain(|diagnostic| !ignores.iter().any(|&(line, rule_id)| line == diagnostic.line && rule_id == diagnostic.rule.id));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::Rule;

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
}
