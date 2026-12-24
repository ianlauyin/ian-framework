use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "image-bytes",
    reason: Some("An image larger than the page needs makes each page load slower, and it stays in the git history."),
};

pub const MAX_BYTES: u64 = 200 * 1024;

/// An image below a folder with this name can have any size.
const EXCEPTION_FOLDER: &str = "large-asset";

pub fn diagnose(path: &Path, bytes: u64) -> Vec<Diagnostic> {
    if !path.starts_with("src") && !path.starts_with("public") {
        return Vec::new();
    }
    if bytes <= MAX_BYTES || path.iter().any(|part| part == EXCEPTION_FOLDER) {
        return Vec::new();
    }
    let problem = format!("This image is {} KB, more than {} KB.", bytes / 1024, MAX_BYTES / 1024);
    let fix = format!(
        "If it is more than 2x its display size, resize it to 2x. Then run `image-optimizer -i {0}`. \
         If it is a PNG and still too large, run `pngquant --quality=90-100 --skip-if-larger --force --ext .png {0}`.",
        path.display()
    );
    vec![Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix)]
}
