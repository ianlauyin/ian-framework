pub mod cfg_on_mod;
pub mod config_import;
pub mod env_name;
pub mod exception_code;
pub mod exception_message;
pub mod impl_order;
pub mod import_order;
pub mod inherent_impl;
pub mod json_camel_case;
pub mod no_comment;
pub mod no_framework_alias;
pub mod no_panic;
pub mod ops_import;
pub mod private_static;
pub mod result_type;
pub mod single_import;
pub mod std_env;
pub mod test_mod;

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::rs::RsFile;

/// A rule gets each `.rs` file of the backend, with the src folders of the backend.
pub type Diagnose = fn(&Path, &RsFile, &[PathBuf]) -> Vec<Diagnostic>;

/// The framework has the env helpers, so two rules have a framework form. `no_comment` is not in a list: an ignore
/// comment cannot stop it, so `rule::check` runs it.
pub const FRAMEWORK_RULES: [Diagnose; 17] = [
    env_name::diagnose_framework,
    private_static::diagnose,
    exception_code::diagnose,
    impl_order::diagnose,
    inherent_impl::diagnose,
    result_type::diagnose,
    import_order::diagnose,
    config_import::diagnose,
    std_env::diagnose_framework,
    cfg_on_mod::diagnose,
    no_panic::diagnose,
    no_framework_alias::diagnose,
    ops_import::diagnose,
    json_camel_case::diagnose,
    single_import::diagnose,
    test_mod::diagnose,
    exception_message::diagnose,
];

pub const PROJECT_RULES: [Diagnose; 17] = [
    env_name::diagnose,
    private_static::diagnose,
    exception_code::diagnose,
    impl_order::diagnose,
    inherent_impl::diagnose,
    result_type::diagnose,
    import_order::diagnose,
    config_import::diagnose,
    std_env::diagnose,
    cfg_on_mod::diagnose,
    no_panic::diagnose,
    no_framework_alias::diagnose,
    ops_import::diagnose,
    json_camel_case::diagnose,
    single_import::diagnose,
    test_mod::diagnose,
    exception_message::diagnose,
];

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    pub(crate) fn with_source(path: &Path, source: &str, srcs: &[PathBuf], diagnose: Diagnose) -> Vec<Diagnostic> {
        let file = RsFile::parse(source).expect("the source is parsed");
        diagnose(path, &file, srcs)
    }
}
