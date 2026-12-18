pub mod api_client_import_location;
pub mod api_service_function_name;
pub mod api_service_import_scope;
pub mod api_types_no_inheritance;
pub mod bind_page_actions_in_component;
pub mod component_entry_shape;
pub mod component_function_signature;
pub mod declaration_order;
pub mod frontend_layer_import_direction;
pub mod no_arrow_fields_in_state_classes;
pub mod no_comment;
pub mod no_direct_browser_http_or_storage;
pub mod no_top_level_arrow;
pub mod operation_log_action_name;
pub mod override_method_order;
pub mod page_controller_file_shape;
pub mod private_method_order;
pub mod state_module_class_shape;
pub mod state_module_import_scope;
pub mod state_module_registration_file;
pub mod typescript_file_name_case;
pub mod typescript_test_location;

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::ts::ParsedTypeScriptFile;

/// A rule gets each `.ts` or `.tsx` file of its side, with the src folders of that side: its `diagnose` function
/// examines the path first.
pub type FileRule = fn(&Path, &ParsedTypeScriptFile, &[PathBuf]) -> Vec<Diagnostic>;

/// `no_comment` is not in a list: an ignore comment cannot stop it, so `rule::check` runs it.
pub const FRAMEWORK_RULES: [FileRule; 19] = [
    no_top_level_arrow::diagnose,
    declaration_order::diagnose,
    typescript_test_location::diagnose,
    no_arrow_fields_in_state_classes::diagnose,
    state_module_class_shape::diagnose,
    state_module_registration_file::diagnose,
    state_module_import_scope::diagnose,
    component_entry_shape::diagnose,
    api_service_function_name::diagnose,
    api_types_no_inheritance::diagnose,
    operation_log_action_name::diagnose,
    page_controller_file_shape::diagnose,
    bind_page_actions_in_component::diagnose,
    private_method_order::diagnose,
    override_method_order::diagnose,
    api_service_import_scope::diagnose,
    frontend_layer_import_direction::diagnose,
    component_function_signature::diagnose,
    typescript_file_name_case::diagnose,
];

/// The framework has the code that sends a request and reads the browser storage, so it does not run the last two.
pub const APPLICATION_RULES: [FileRule; 21] = [
    no_top_level_arrow::diagnose,
    declaration_order::diagnose,
    typescript_test_location::diagnose,
    no_arrow_fields_in_state_classes::diagnose,
    state_module_class_shape::diagnose,
    state_module_registration_file::diagnose,
    state_module_import_scope::diagnose,
    component_entry_shape::diagnose,
    api_service_function_name::diagnose,
    api_types_no_inheritance::diagnose,
    operation_log_action_name::diagnose,
    page_controller_file_shape::diagnose,
    bind_page_actions_in_component::diagnose,
    private_method_order::diagnose,
    override_method_order::diagnose,
    api_service_import_scope::diagnose,
    frontend_layer_import_direction::diagnose,
    component_function_signature::diagnose,
    typescript_file_name_case::diagnose,
    no_direct_browser_http_or_storage::diagnose,
    api_client_import_location::diagnose,
];

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    pub(crate) fn with_source(path: &Path, source: &str, diagnose: FileRule) -> Vec<Diagnostic> {
        with_srcs(path, source, &[], diagnose)
    }

    pub(crate) fn with_srcs(path: &Path, source: &str, srcs: &[PathBuf], diagnose: FileRule) -> Vec<Diagnostic> {
        let file = ParsedTypeScriptFile::parse(path, source).expect("the source is parsed");
        diagnose(path, &file, srcs)
    }
}
