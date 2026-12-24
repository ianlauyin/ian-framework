pub mod nested_crate;

use crate::lint::rule::StructureDiagnose;

pub const RULES: &[StructureDiagnose] = &[nested_crate::diagnose];
