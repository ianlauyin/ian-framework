pub mod all_static_class_private_helper;
pub mod class_method_order;
pub mod component_signature;
pub mod function_in_object;
pub mod image_import_name;
pub mod no_import_meta_glob;
pub mod single_method_class;
pub mod type_assertion;

use crate::lint::rule::TsDiagnose;

pub const RULES: &[TsDiagnose] = &[
    all_static_class_private_helper::diagnose,
    class_method_order::diagnose,
    component_signature::diagnose,
    function_in_object::diagnose,
    image_import_name::diagnose,
    no_import_meta_glob::diagnose,
    single_method_class::diagnose,
    type_assertion::diagnose,
];
