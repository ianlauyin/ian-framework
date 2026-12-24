pub mod cfg_on_mod;
pub mod exception_code;
pub mod import_group_order;
pub mod no_import_alias;
pub mod result_type;
pub mod test_mod_name_and_place;
pub mod type_impl_group;

use crate::lint::rule::RsDiagnose;

pub const RULES: &[RsDiagnose] = &[
    cfg_on_mod::diagnose,
    exception_code::diagnose,
    import_group_order::diagnose,
    no_import_alias::diagnose,
    result_type::diagnose,
    test_mod_name_and_place::diagnose,
    type_impl_group::diagnose,
];

#[cfg(test)]
pub(crate) mod tests {
    use std::path::Path;

    use crate::diagnostic::Diagnostic;
    use crate::file::rs::RsFile;
    use crate::lint::rule::RsDiagnose;

    pub(crate) fn with_source(path: &Path, source: &str, diagnose: RsDiagnose) -> Vec<Diagnostic> {
        let file = RsFile::parse(source).expect("the source is parsed");
        diagnose(path, &file)
    }
}
