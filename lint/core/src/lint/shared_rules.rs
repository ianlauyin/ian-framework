//! The rules that are the same in each linter. `core` always runs them.

pub mod css;
pub mod fe_structure;
pub mod image;
pub mod rs;
pub mod ts;

use crate::lint::rule::Rules;

/// Each linter runs these rules. A rule runs only on the files of its language.
pub const SHARED_RULES: Rules = Rules {
    fe: fe_structure::RULES,
    image: image::RULES,
    css: css::RULES,
    rs: rs::RULES,
    ts: ts::RULES,
};
