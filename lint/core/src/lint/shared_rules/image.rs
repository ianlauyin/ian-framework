pub mod image_bytes;

use crate::lint::rule::ImageDiagnose;

pub const RULES: &[ImageDiagnose] = &[image_bytes::diagnose];
