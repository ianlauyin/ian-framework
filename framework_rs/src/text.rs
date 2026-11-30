pub fn non_blank(raw: &str) -> Option<&str> {
    Some(raw.trim()).filter(|text| !text.is_empty())
}
