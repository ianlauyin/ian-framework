pub mod cfg_on_mod;
pub mod config_import;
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
pub mod test_mod;

use crate::lint::rule::RsDiagnose;

pub const RULES: &[RsDiagnose] = &[
    cfg_on_mod::diagnose,
    config_import::diagnose,
    exception_code::diagnose,
    impl_order::diagnose,
    import_order::diagnose,
    inherent_impl::diagnose,
    no_comment::diagnose,
    no_framework_alias::diagnose,
    no_panic::diagnose,
    ops_import::diagnose,
    private_static::diagnose,
    result_type::diagnose,
    single_import::diagnose,
    test_mod::diagnose,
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
