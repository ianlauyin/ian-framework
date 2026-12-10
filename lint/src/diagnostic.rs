use std::path::{Path, PathBuf};

use crate::color::{CYAN, GREEN, RED, YELLOW, paint};
use crate::rule::Rule;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Diagnostic {
    pub path: PathBuf,
    pub line: u32,
    pub column: u32,
    pub rule: Rule,
    pub problem: String,
    pub fix: String,
}

impl Diagnostic {
    pub fn new(
        path: &Path,
        line: u32,
        column: u32,
        rule: Rule,
        problem: impl Into<String>,
        fix: impl Into<String>,
    ) -> Self {
        Self {
            path: path.to_path_buf(),
            line,
            column,
            rule,
            problem: problem.into(),
            fix: fix.into(),
        }
    }

    pub fn render(&self, color: bool) -> String {
        let location = format!("{}:{}:{}", self.path.display(), self.line, self.column);
        let rule = format!("ian-lint/{}", self.rule.id);
        format!(
            "{} {}: {}\n    {} {}",
            paint(&location, color.then_some(CYAN)),
            paint(&rule, color.then_some(RED)),
            highlight(&self.problem, color),
            paint("fix:", color.then_some(GREEN)),
            highlight(&self.fix, color)
        )
    }
}

fn highlight(text: &str, color: bool) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('`') {
        let Some((quoted, tail)) = after.split_once('`') else {
            break;
        };
        out += before;
        out += &paint(&format!("`{quoted}`"), color.then_some(YELLOW));
        rest = tail;
    }
    out + rest
}
