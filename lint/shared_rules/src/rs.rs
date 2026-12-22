pub mod cfg_on_mod;
pub mod config_import;
pub mod env_name;
pub mod exception_code;
pub mod impl_order;
pub mod import_order;
pub mod inherent_impl;
pub mod no_comment;
pub mod no_framework_alias;
pub mod no_panic;
pub mod ops_import;
pub mod private_static;
pub mod result_type;
pub mod single_import;
pub mod std_env;
pub mod test_mod;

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
