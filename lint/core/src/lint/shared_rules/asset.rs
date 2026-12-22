pub mod image_bytes;

use crate::lint::rule::AssetDiagnose;

pub const RULES: &[AssetDiagnose] = &[image_bytes::diagnose];
