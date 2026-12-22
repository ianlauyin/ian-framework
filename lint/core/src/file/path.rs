use std::ffi::OsStr;
use std::path::{Path, PathBuf};

pub trait PathExt {
    /// The last part of the path. `None` when it is not UTF-8.
    fn name(&self) -> Option<&str>;
}

impl PathExt for Path {
    fn name(&self) -> Option<&str> {
        self.file_name().and_then(OsStr::to_str)
    }
}

/// The place of a file in its package. The path of the file is relative to the package folder.
///
/// A file in `src` has the place of its path below `src`. Each other file keeps its path, so a file in the `tests`
/// folder next to `src` has a place in `tests`.
#[derive(Clone)]
pub struct Place {
    rel: PathBuf,
}

impl Place {
    pub fn new(path: &Path) -> Self {
        Self {
            rel: path.strip_prefix("src").unwrap_or(path).to_path_buf(),
        }
    }

    /// In the folder `name`, or the Rust module file `{name}.rs` of that folder.
    pub fn in_folder(&self, name: &str) -> bool {
        let mut parts = self.rel.iter();
        let Some(first) = parts.next() else { return false };
        if parts.next().is_some() {
            first == name
        } else {
            first.to_str().and_then(|file| file.strip_suffix(".rs")) == Some(name)
        }
    }

    pub fn is_file(&self, name: &str) -> bool {
        self.rel == Path::new(name)
    }

    pub fn parts(&self) -> Vec<&str> {
        self.rel.iter().filter_map(OsStr::to_str).collect()
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{PathExt as _, Place};

    #[test]
    fn name_is_the_last_part() {
        assert_eq!(Path::new("src/util/a.ts").name(), Some("a.ts"));
        assert_eq!(Path::new("src/util").name(), Some("util"));
        assert_eq!(Path::new("").name(), None);
    }

    #[test]
    fn place_of_a_source_file_is_its_path_below_src() {
        assert_eq!(Place::new(Path::new("src/util/ajax/a.ts")).parts(), ["util", "ajax", "a.ts"]);
        assert_eq!(Place::new(Path::new("tests/util/a.test.ts")).parts(), ["tests", "util", "a.test.ts"]);
        assert_eq!(Place::new(Path::new("vite.config.ts")).parts(), ["vite.config.ts"]);
        assert!(Place::new(Path::new("src/main.rs")).is_file("main.rs"));
        assert!(!Place::new(Path::new("src/bin/main.rs")).is_file("main.rs"));
    }

    #[test]
    fn folder_has_its_files_and_its_rust_module_file() {
        let in_tests = ["tests/a.rs", "src/tests/a.rs", "src/tests.rs", "src/test.rs", "src/a/tests/b.rs", "src/tests_a/b.rs"].map(|path| Place::new(Path::new(path)).in_folder("tests"));
        assert_eq!(in_tests, [true, true, true, false, false, false]);
    }
}
