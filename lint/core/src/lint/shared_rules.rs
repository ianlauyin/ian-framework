//! The rules that are the same in each linter. `core` always runs them.

pub mod fe_structure;
pub mod rs;
pub mod rs_structure;
pub mod ts;

use crate::lint::rule::Rules;

/// Each linter runs these rules. A rule runs only on the files of its language.
pub const SHARED_RULES: Rules = Rules {
    project_structure: &[],
    fe_structure: fe_structure::RULES,
    rs_structure: rs_structure::RULES,
    image: &[],
    css: &[],
    rs: rs::RULES,
    ts: ts::RULES,
};
