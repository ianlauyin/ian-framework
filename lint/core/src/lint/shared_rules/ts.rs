pub mod all_static_class_private_helper;
pub mod const_name;
pub mod declaration_order;
pub mod effect_explicit_dependencies;
pub mod function_in_object;
pub mod image_import_name;
pub mod no_comment;
pub mod no_import_meta_glob;
pub mod override_method_order;
pub mod private_method_last;
pub mod round_scale;
pub mod single_method_class;
pub mod type_assertion;

use crate::lint::rule::TsDiagnose;

pub const RULES: &[TsDiagnose] = &[
    all_static_class_private_helper::diagnose,
    const_name::diagnose,
    declaration_order::diagnose,
    effect_explicit_dependencies::diagnose,
    function_in_object::diagnose,
    image_import_name::diagnose,
    no_comment::diagnose,
    no_import_meta_glob::diagnose,
    override_method_order::diagnose,
    private_method_last::diagnose,
    round_scale::diagnose,
    single_method_class::diagnose,
    type_assertion::diagnose,
];

#[cfg(test)]
pub(crate) mod tests {
    use std::path::Path;

    use crate::diagnostic::Diagnostic;
    use crate::file::ts::TsFile;
    use crate::lint::rule::TsDiagnose;

    pub(crate) fn with_source(path: &Path, source: &str, diagnose: TsDiagnose) -> Vec<Diagnostic> {
        let file = TsFile::parse(path, source).expect("the source is parsed");
        diagnose(path, &file)
    }
}
