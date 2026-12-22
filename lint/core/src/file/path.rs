use std::ffi::OsStr;
use std::path::Path;

pub trait PathExt {
    /// The last part of the path. `None` when it is not UTF-8.
    fn name(&self) -> Option<&str>;
}

impl PathExt for Path {
    fn name(&self) -> Option<&str> {
        self.file_name().and_then(OsStr::to_str)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::PathExt as _;

    #[test]
    fn name_is_the_last_part() {
        assert_eq!(Path::new("src/util/a.ts").name(), Some("a.ts"));
        assert_eq!(Path::new("src/util").name(), Some("util"));
        assert_eq!(Path::new("").name(), None);
    }
}
