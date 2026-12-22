pub mod test_location;

use crate::lint::rule::FeDiagnose;

pub const RULES: &[FeDiagnose] = &[test_location::diagnose];
