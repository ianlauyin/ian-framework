use std::fmt;
use std::path::{Path, PathBuf};

use crate::color::{CYAN, GREEN, RED, paint};
use crate::rule::Rule;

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
            Self::IanLint => "ian-project-lint",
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
    pub fn ian_project_lint(path: &Path, line: u32, column: u32, rule: Rule, problem: impl Into<String>, fix: impl Into<String>) -> Self {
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
    use super::*;
    #[test]
    fn ian_project_lint_diagnostic_has_the_fix_line() {
        let diagnostic = Diagnostic::ian_project_lint(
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
            "src/a.css:2:1 ian-project-lint/single-root-selector: `.b` is a second root selector.\n    fix: Nest it in `.a`."
        );
    }
}
