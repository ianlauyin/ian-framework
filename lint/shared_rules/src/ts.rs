pub mod all_static_class_private_helper;
pub mod const_name;
pub mod declaration_order;
pub mod effect_explicit_dependencies;
pub mod file_name;
pub mod function_form;
pub mod function_in_object;
pub mod image_import_name;
pub mod no_comment;
pub mod no_import_meta_glob;
pub mod override_method_order;
pub mod private_method_last;
pub mod round_scale;
pub mod single_method_class;
pub mod type_assertion;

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
