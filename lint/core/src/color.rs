pub const RED: &str = "38;2;220;107;106";
pub const YELLOW: &str = "38;2;255;215;1";
pub const GREEN: &str = "32";
pub const CYAN: &str = "36";
pub const DIM: &str = "2";

pub fn paint(text: &str, code: Option<&str>) -> String {
    match code {
        Some(code) => format!("\x1b[{code}m{text}\x1b[0m"),
        None => text.to_owned(),
    }
}
