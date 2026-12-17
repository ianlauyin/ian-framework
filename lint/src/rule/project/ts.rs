pub mod ajax_call_place;
pub mod no_browser_io;

use crate::rule::shared::ts::Diagnose;

/// The framework has the code that sends a request and reads the browser storage, so only the project ruleset runs
/// these rules.
pub const RULES: [Diagnose; 2] = [no_browser_io::diagnose, ajax_call_place::diagnose];
