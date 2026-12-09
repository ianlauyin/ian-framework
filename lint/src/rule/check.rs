use std::fs;
use std::path::{Path, PathBuf};

use crate::config::Ruleset;
use crate::diagnostic::Diagnostic;
use crate::file::css::source::CssFile;
use crate::file::rs::source::RsFile;
use crate::file::ts::source::TsFile;
use crate::file_tree;
use crate::ruleset::rules;

/// A comment with this text and a rule id stops that rule on one line.
///
/// A comment after code stops the rule on its own line. A comment that is alone on its line stops it on the next line.
/// Example: `// ian-lint-ignore no-panic: the reason`.
pub const IGNORE_MARKER: &str = "ian-lint-ignore";

/// `path` is relative to `root`. The error is for a file that this program cannot read or parse.
pub fn check_file(
    root: &Path,
    path: &Path,
    srcs: &[PathBuf],
    ruleset: Ruleset,
) -> Result<Vec<Diagnostic>, String> {
    let rules = rules(ruleset);
    let full = root.join(path);
    let source =
        fs::read_to_string(&full).map_err(|error| format!("{}: {error}", full.display()))?;
    let name = file_tree::file_name(path);
    let mut diagnostics = Vec::new();
    if name.ends_with(".css") {
        let file = CssFile::parse(path, &source, srcs);
        for rule in rules.css {
            diagnostics.extend((rule.check)(&file));
        }
    } else if name.ends_with(".rs") {
        let ast = syn::parse_file(&source).map_err(|error| {
            let start = error.span().start();
            format!(
                "{}:{}:{}: The file does not parse: {error}",
                full.display(),
                start.line,
                start.column + 1
            )
        })?;
        let file = RsFile::new(path, &source, Some(&ast), srcs);
        for rule in rules.rs {
            diagnostics.extend((rule.check)(&file));
        }
    } else {
        let file = TsFile::parse(root, path, &source, srcs)
            .map_err(|error| format!("{}:{error}", full.display()))?;
        let test = file_tree::in_tests(path, srcs);
        for rule in rules.ts.iter().filter(|rule| rule.tests || !test) {
            diagnostics.extend((rule.check)(&file));
        }
    }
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
