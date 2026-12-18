pub mod api_error_message_constant;
pub mod app_config_read_location;
pub mod app_error_result_type;
pub mod error_code_constant;
pub mod framework_environment_access;
pub mod import_order;
pub mod inherent_before_trait_impls;
pub mod inherent_impl_colocation;
pub mod json_camel_case;
pub mod no_comment;
pub mod no_direct_std_env_read;
pub mod no_framework_alias;
pub mod no_panic_prone_operations;
pub mod one_name_per_use;
pub mod ops_module_import_scope;
pub mod private_static;
pub mod target_os_module_gates;
pub mod unit_test_module_layout;

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::rs::ParsedRustFile;

/// A rule gets each `.rs` file of the backend, with the src folders of the backend.
pub type FileRule = fn(&Path, &ParsedRustFile, &[PathBuf]) -> Vec<Diagnostic>;

/// The framework has the env helpers, so two rules have a framework form. `no_comment` is not in a list: an ignore
/// comment cannot stop it, so `rule::check` runs it.
pub const FRAMEWORK_RULES: [FileRule; 17] = [
    framework_environment_access::diagnose_framework,
    private_static::diagnose,
    error_code_constant::diagnose,
    inherent_before_trait_impls::diagnose,
    inherent_impl_colocation::diagnose,
    app_error_result_type::diagnose,
    import_order::diagnose,
    app_config_read_location::diagnose,
    no_direct_std_env_read::diagnose_framework,
    target_os_module_gates::diagnose,
    no_panic_prone_operations::diagnose,
    no_framework_alias::diagnose,
    ops_module_import_scope::diagnose,
    json_camel_case::diagnose,
    one_name_per_use::diagnose,
    unit_test_module_layout::diagnose,
    api_error_message_constant::diagnose,
];

pub const APPLICATION_RULES: [FileRule; 17] = [
    framework_environment_access::diagnose,
    private_static::diagnose,
    error_code_constant::diagnose,
    inherent_before_trait_impls::diagnose,
    inherent_impl_colocation::diagnose,
    app_error_result_type::diagnose,
    import_order::diagnose,
    app_config_read_location::diagnose,
    no_direct_std_env_read::diagnose,
    target_os_module_gates::diagnose,
    no_panic_prone_operations::diagnose,
    no_framework_alias::diagnose,
    ops_module_import_scope::diagnose,
    json_camel_case::diagnose,
    one_name_per_use::diagnose,
    unit_test_module_layout::diagnose,
    api_error_message_constant::diagnose,
];

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    pub(crate) fn with_source(path: &Path, source: &str, srcs: &[PathBuf], diagnose: FileRule) -> Vec<Diagnostic> {
        let file = ParsedRustFile::parse(source).expect("the source is parsed");
        diagnose(path, &file, srcs)
    }
}
