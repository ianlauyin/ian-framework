use std::path::Path;

use ian_lint::rule::rs::job_folder::diagnose;
use ian_lint_core::file::rs::RsFile;

const SOURCE: &str = "\
use ian_framework_rs::job::Job;
use ian_framework_rs::job::{Job, Schedule};
use ian_framework_rs::job;

struct Upkeep;

impl job::Job for Upkeep {}

impl ian_framework_rs::job::Job for Upkeep {}
";

#[test]
fn the_job_trait_outside_the_job_module_fails() {
    for path in ["src/main.rs", "src/lib.rs", "src/files/trash.rs", "src/jobs.rs"] {
        let found = diagnose(Path::new(path), &RsFile::parse(SOURCE).unwrap());
        let mut lines: Vec<_> = found.iter().map(|item| item.line).collect();
        lines.sort_unstable();
        assert_eq!(lines, [1, 2, 7, 9]);
        assert_eq!(found[0].rule.id, "job-folder");
        assert_eq!(found[0].problem, "The framework `Job` trait is used outside the `job` module.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Move the job into a file in `src/job/`.");
    }
}

#[test]
fn the_job_trait_in_the_job_module_passes() {
    for path in ["src/job/rates.rs", "src/job/mpf/source.rs", "src/job.rs"] {
        assert!(diagnose(Path::new(path), &RsFile::parse(SOURCE).unwrap()).is_empty());
    }
}

#[test]
fn the_start_of_a_job_passes_in_each_file() {
    let source = "\
use ian_framework_rs::job::spawn;
use ian_framework_rs::job::Schedule;

use crate::job::rates::RatesJob;
use crate::model::job::Job;

fn run() {
    spawn(RatesJob, shutdown);
}
";
    assert!(diagnose(Path::new("src/lib.rs"), &RsFile::parse(source).unwrap()).is_empty());
}
