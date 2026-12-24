pub mod ajax_call_place;
pub mod ajax_import;
pub mod ajax_name;
pub mod ajax_no_extends;
pub mod capture_action_name;
pub mod component_folder;
pub mod const_name;
pub mod file_name;
pub mod function_form;
pub mod jsx_prop_read;
pub mod layer_import;
pub mod module_import;
pub mod module_registration;
pub mod module_shape;
pub mod no_arrow_method;
pub mod no_browser_io;
pub mod no_comment;
pub mod page_action_first;
pub mod page_context;

#[cfg(test)]
pub(crate) mod tests {
    use std::path::Path;

    use ian_lint_core::diagnostic::Diagnostic;
    use ian_lint_core::file::ts::TsFile;
    use ian_lint_core::lint::rule::TsDiagnose;

    pub(crate) fn with_source(path: &Path, source: &str, diagnose: TsDiagnose) -> Vec<Diagnostic> {
        let file = TsFile::parse(path, source).expect("the source is parsed");
        diagnose(path, &file)
    }
}
