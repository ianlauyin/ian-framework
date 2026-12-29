use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "job-folder",
    reason: Some("All the jobs of an app are in the `job` module, so a reader finds each job in one place."),
};

const JOB_TRAITS: [&[&str]; 2] = [
    &["ian_framework_rs", "job", "Job"],
    // After `use ian_framework_rs::job`.
    &["job", "Job"],
];

pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    if path.starts_with("src/job") || path == Path::new("src/job.rs") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for job_trait in JOB_TRAITS {
        for (line, column) in file.uses_of(job_trait) {
            diagnostics.push(Diagnostic::ian_lint(
                path,
                line,
                column,
                RULE,
                "The framework `Job` trait is used outside the `job` module.",
                "Move the job into a file in `src/job/`.",
            ));
        }
    }
    diagnostics
}
