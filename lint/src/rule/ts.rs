pub mod ajax_call_place;
pub mod ajax_import;
pub mod ajax_name;
pub mod ajax_no_extends;
pub mod capture_action_name;
pub mod component_folder;
pub mod component_props;
pub mod declaration_order;
pub mod file_name;
pub mod layer_import;
pub mod module_import;
pub mod module_registration;
pub mod module_shape;
pub mod no_arrow_method;
pub mod no_browser_io;
pub mod no_comment;
pub mod no_top_level_arrow;
pub mod override_method_order;
pub mod page_action_first;
pub mod page_context;
pub mod private_method_order;
pub mod test_path;

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::ts::TsFile;

/// A rule gets each `.ts` or `.tsx` file of its side, with the src folders of that side: its `diagnose` function
/// examines the path first.
pub type Diagnose = fn(&Path, &TsFile, &[PathBuf]) -> Vec<Diagnostic>;

/// `no_comment` is not in a list: an ignore comment cannot stop it, so `rule::check` runs it.
pub const FRAMEWORK_RULES: [Diagnose; 19] = [
    no_top_level_arrow::diagnose,
    declaration_order::diagnose,
    test_path::diagnose,
    no_arrow_method::diagnose,
    module_shape::diagnose,
    module_registration::diagnose,
    module_import::diagnose,
    component_folder::diagnose,
    ajax_name::diagnose,
    ajax_no_extends::diagnose,
    capture_action_name::diagnose,
    page_context::diagnose,
    page_action_first::diagnose,
    private_method_order::diagnose,
    override_method_order::diagnose,
    ajax_import::diagnose,
    layer_import::diagnose,
    component_props::diagnose,
    file_name::diagnose,
];

/// The framework has the code that sends a request and reads the browser storage, so it does not run the last two.
pub const PROJECT_RULES: [Diagnose; 21] = [
    no_top_level_arrow::diagnose,
    declaration_order::diagnose,
    test_path::diagnose,
    no_arrow_method::diagnose,
    module_shape::diagnose,
    module_registration::diagnose,
    module_import::diagnose,
    component_folder::diagnose,
    ajax_name::diagnose,
    ajax_no_extends::diagnose,
    capture_action_name::diagnose,
    page_context::diagnose,
    page_action_first::diagnose,
    private_method_order::diagnose,
    override_method_order::diagnose,
    ajax_import::diagnose,
    layer_import::diagnose,
    component_props::diagnose,
    file_name::diagnose,
    no_browser_io::diagnose,
    ajax_call_place::diagnose,
];

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    pub(crate) fn with_source(path: &Path, source: &str, diagnose: Diagnose) -> Vec<Diagnostic> {
        with_srcs(path, source, &[], diagnose)
    }

    pub(crate) fn with_srcs(path: &Path, source: &str, srcs: &[PathBuf], diagnose: Diagnose) -> Vec<Diagnostic> {
        let file = TsFile::parse(path, source).expect("the source is parsed");
        diagnose(path, &file, srcs)
    }
}
