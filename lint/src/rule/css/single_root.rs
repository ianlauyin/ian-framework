// The file has more than one root selector.
// Keep one root selector. Nest each other selector in its block.
// Why a lint rule: The styles of one `index.css` stay under the root of its component.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::css::CssFile;
use crate::file::css::parse::Kind;
use crate::file::css::selector::selectors;
use crate::file::place::{Place, file_name};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "css-single-root",
    reason: "The styles of one `index.css` stay under the root of its component.",
};

const FILE: &str = "index.css";

pub fn diagnose(path: &Path, file: &CssFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if file_name(path) != FILE || Place::new(path, srcs).is_file(FILE) {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    let mut roots = 0;
    for item in &file.items {
        let Kind::Rule { selector_end, .. } = &item.kind else {
            continue;
        };
        let text = &file.source[item.start as usize..*selector_end as usize];
        for (offset, _) in selectors(text) {
            roots += 1;
            if roots > 1 {
                let (line, column) = file.position(item.start + offset as u32);
                diagnostics.push(Diagnostic::new(
                    path,
                    line,
                    column,
                    RULE,
                    "The file has more than one root selector.",
                    "Keep one root selector. Nest each other selector in its block.",
                ));
            }
        }
    }
    diagnostics
}
