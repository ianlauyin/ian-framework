pub mod nested_selector;
pub mod no_comment;

use crate::lint::rule::CssDiagnose;

pub const RULES: &[CssDiagnose] = &[nested_selector::diagnose, no_comment::diagnose];
