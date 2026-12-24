pub mod nested_package;
pub mod test_location;

use crate::lint::rule::StructureDiagnose;

pub const RULES: &[StructureDiagnose] = &[nested_package::diagnose, test_location::diagnose];
