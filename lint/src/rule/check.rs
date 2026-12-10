use std::fs;
use std::path::{Path, PathBuf};

use crate::config::Ruleset;
use crate::diagnostic::Diagnostic;
use crate::file::css::CssFile;
use crate::file::place::file_name;
use crate::file::rs::RsFile;
use crate::file::ts::TsFile;
use crate::rule::{css, rs, ts};

/// A comment with this text and a rule id stops that rule on one line.
///
/// A comment after code stops the rule on its own line. A comment that is alone on its line stops it on the next line.
/// Example: `// ian-lint-ignore no-panic: the reason`.
pub const IGNORE_MARKER: &str = "ian-lint-ignore";

/// `path` is relative to `root`, and `srcs` has the src folders of the side of the file. The error is for a file that
/// this program cannot read or parse.
pub fn check_file(
    root: &Path,
    path: &Path,
    srcs: &[PathBuf],
    ruleset: Ruleset,
) -> Result<Vec<Diagnostic>, String> {
    let full = root.join(path);
    let source =
        fs::read_to_string(&full).map_err(|error| format!("{}: {error}", full.display()))?;
    let name = file_name(path);
    let mut diagnostics: Vec<Diagnostic> = if name.ends_with(".css") {
        let file = CssFile::parse(&source);
        let rules = match ruleset {
            Ruleset::Framework => &css::FRAMEWORK_RULES[..],
            Ruleset::Project => &css::PROJECT_RULES[..],
        };
        let found = rules
            .iter()
            .flat_map(|diagnose| diagnose(path, &file, srcs));
        found.collect()
    } else if name.ends_with(".rs") {
        let file = RsFile::parse(&source).map_err(|error| format!("{}:{error}", full.display()))?;
        let rules = match ruleset {
            Ruleset::Framework => &rs::FRAMEWORK_RULES[..],
            Ruleset::Project => &rs::PROJECT_RULES[..],
        };
        let found = rules
            .iter()
            .flat_map(|diagnose| diagnose(path, &file, srcs));
        found.collect()
    } else {
        let file =
            TsFile::parse(path, &source).map_err(|error| format!("{}:{error}", full.display()))?;
        let rules = match ruleset {
            Ruleset::Framework => &ts::FRAMEWORK_RULES[..],
            Ruleset::Project => &ts::PROJECT_RULES[..],
        };
        let found = rules
            .iter()
            .flat_map(|diagnose| diagnose(path, &file, srcs));
        found.collect()
    };
    suppress(&mut diagnostics, &source);
    Ok(diagnostics)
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
    diagnostics.retain(|diagnostic| {
        !ignores
            .iter()
            .any(|&(line, rule_id)| line == diagnostic.line && rule_id == diagnostic.rule.id)
    });
}
