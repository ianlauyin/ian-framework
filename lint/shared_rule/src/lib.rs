//! The rules that more than one linter can use.
//!
//! Each rule module exports its `RULE` and its `diagnose`. A linter puts the rules that it uses in its `Rules`.

pub mod fe_structure;
pub mod rs;
pub mod rs_structure;
pub mod ts;
