use std::ffi::OsStr;
use std::path::Path;

pub trait PathExt {
    /// The last part of the path. `None` when it is not UTF-8.
    fn name(&self) -> Option<&str>;

    /// The name before its first `.`: `a` for `a.test.ts`. `None` when the name is not UTF-8.
    fn stem(&self) -> Option<&str>;
}

impl PathExt for Path {
    fn name(&self) -> Option<&str> {
        self.file_name().and_then(OsStr::to_str)
    }

    fn stem(&self) -> Option<&str> {
        self.name()?.split('.').next()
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

    #[test]
    fn stem_is_the_name_before_its_first_dot() {
        assert_eq!(Path::new("src/util/a.test.ts").stem(), Some("a"));
        assert_eq!(Path::new("src/util").stem(), Some("util"));
        assert_eq!(Path::new("").stem(), None);
    }
}
