pub mod cfg_on_mod;
pub mod config_import;
pub mod env_name;
pub mod exception_code;
pub mod exception_message;
pub mod exception_new;
pub mod impl_order;
pub mod import_order;
pub mod inherent_impl;
pub mod json_camel_case;
pub mod no_framework_alias;
pub mod no_nested_import;
pub mod no_panic;
pub mod no_self_import;
pub mod no_super;
pub mod ops_import;
pub mod private_static;
pub mod result_type;
pub mod serde_rename_all;
pub mod single_import;
pub mod std_env;
pub mod super_path;
pub mod test_crate_path;
pub mod test_mod;

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::rs::RsFile;

/// A rule gets each `.rs` file of the backend, with the src folders of the backend.
pub type Diagnose = fn(&Path, &RsFile, &[PathBuf]) -> Vec<Diagnostic>;

pub const FRAMEWORK_RULES: [Diagnose; 14] = [
    private_static::diagnose,
    super_path::diagnose,
    env_name::diagnose_framework,
    exception_new::diagnose_framework,
    exception_code::diagnose,
    impl_order::diagnose,
    inherent_impl::diagnose,
    result_type::diagnose,
    import_order::diagnose,
    no_nested_import::diagnose,
    no_self_import::diagnose,
    cfg_on_mod::diagnose,
    test_crate_path::diagnose,
    no_panic::diagnose_framework,
];

pub const PROJECT_RULES: [Diagnose; 24] = [
    env_name::diagnose,
    private_static::diagnose,
    super_path::diagnose,
    exception_new::diagnose,
    exception_code::diagnose,
    impl_order::diagnose,
    inherent_impl::diagnose,
    result_type::diagnose,
    import_order::diagnose,
    no_nested_import::diagnose,
    config_import::diagnose,
    std_env::diagnose,
    no_self_import::diagnose,
    cfg_on_mod::diagnose,
    test_crate_path::diagnose,
    no_panic::diagnose,
    no_framework_alias::diagnose,
    ops_import::diagnose,
    json_camel_case::diagnose,
    single_import::diagnose,
    no_super::diagnose,
    test_mod::diagnose,
    exception_message::diagnose,
    serde_rename_all::diagnose,
];

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    pub(crate) fn with_source(path: &Path, source: &str, srcs: &[PathBuf], diagnose: Diagnose) -> Vec<Diagnostic> {
        let file = RsFile::parse(source).expect("the source is parsed");
        diagnose(path, &file, srcs)
    }
}
