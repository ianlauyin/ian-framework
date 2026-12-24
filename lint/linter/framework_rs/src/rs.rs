pub mod env_access;
pub mod no_panic;

#[cfg(test)]
pub(crate) mod tests {
    use std::path::Path;

    use ian_lint_core::diagnostic::Diagnostic;
    use ian_lint_core::file::rs::RsFile;
    use ian_lint_core::lint::rule::RsDiagnose;

    pub(crate) fn with_source(path: &Path, source: &str, diagnose: RsDiagnose) -> Vec<Diagnostic> {
        let file = RsFile::parse(source).expect("the source is parsed");
        diagnose(path, &file)
    }
}
