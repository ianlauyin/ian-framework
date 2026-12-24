use std::fmt;
use std::path::Path;
use std::path::PathBuf;

use crate::color::CYAN;
use crate::color::GREEN;
use crate::color::RED;
use crate::color::paint;
use crate::lint::rule::Rule;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Linter {
    Biome,
    IanLint,
    Stylelint,
}

impl fmt::Display for Linter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Biome => "biome",
            Self::IanLint => "ian-lint",
            Self::Stylelint => "stylelint",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Diagnostic {
    pub path: PathBuf,
    pub line: u32,
    pub column: u32,
    pub linter: Linter,
    pub rule: Rule,
    pub problem: String,
    pub fix: Option<String>,
}

impl Diagnostic {
    pub fn ian_lint(path: &Path, line: u32, column: u32, rule: Rule, problem: impl Into<String>, fix: impl Into<String>) -> Self {
        Self {
            path: path.to_path_buf(),
            line,
            column,
            linter: Linter::IanLint,
            rule,
            problem: problem.into(),
            fix: Some(fix.into()),
        }
    }

    pub fn tool(linter: Linter, path: PathBuf, line: u32, column: u32, rule: String, problem: String) -> Self {
        Self {
            path,
            line,
            column,
            linter,
            // The id is leaked: the program runs one time and exits.
            rule: Rule { id: rule.leak(), reason: None },
            problem,
            fix: None,
        }
    }

    pub fn render(&self, color: bool) -> String {
        let location = format!("{}:{}:{}", self.path.display(), self.line, self.column);
        let rule = format!("{}/{}", self.linter, self.rule.id);
        let text = format!("{} {}: {}", paint(&location, color.then_some(CYAN)), paint(&rule, color.then_some(RED)), self.problem);
        match &self.fix {
            Some(fix) => format!("{text}\n    {} {}", paint("fix:", color.then_some(GREEN)), fix),
            None => text,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::path::PathBuf;

    use super::Diagnostic;
    use super::Linter;

    use crate::lint::rule::Rule;

    fn ian_lint() -> Diagnostic {
        let rule = Rule {
            id: "single-root-selector",
            reason: Some("reason"),
        };
        Diagnostic::ian_lint(Path::new("src/a.css"), 2, 1, rule, "`.b` is a second root selector.", "Nest it in `.a`.")
    }

    #[test]
    fn ian_lint_diagnostic_has_the_fix_line() {
        assert_eq!(
            ian_lint().render(false),
            "src/a.css:2:1 ian-lint/single-root-selector: `.b` is a second root selector.\n    fix: Nest it in `.a`."
        );
    }

    #[test]
    fn tool_diagnostic_has_no_fix_line_and_no_reason() {
        let diagnostic = Diagnostic::tool(Linter::Stylelint, PathBuf::from("src/a.css"), 3, 4, "color-hex-length".to_owned(), "problem".to_owned());
        assert_eq!(diagnostic.rule.reason, None);
        assert_eq!(diagnostic.render(false), "src/a.css:3:4 stylelint/color-hex-length: problem");
    }

    #[test]
    fn color_is_on_the_location_the_rule_and_the_fix_label() {
        assert_eq!(
            ian_lint().render(true),
            "\x1b[36msrc/a.css:2:1\x1b[0m \x1b[38;2;220;107;106mian-lint/single-root-selector\x1b[0m: `.b` is a second root selector.\n    \x1b[32mfix:\x1b[0m Nest it in `.a`."
        );
    }
}
