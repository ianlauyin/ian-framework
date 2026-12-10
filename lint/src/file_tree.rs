use std::collections::BTreeSet;
use std::ops::Bound;
use std::path::{Path, PathBuf};

use ignore::WalkBuilder;

const NODE_MODULES: &str = "node_modules";

/// All files below the root, without the `node_modules` folders. Each path is relative to the root.
#[derive(Default)]
pub struct FileTree {
    pub root: PathBuf,
    pub files: BTreeSet<PathBuf>,
}

impl FileTree {
    pub fn walk(root: &Path) -> (Self, Vec<String>) {
        let mut files = BTreeSet::new();
        let mut errors = Vec::new();
        let walk = WalkBuilder::new(root)
            .require_git(false)
            .filter_entry(|entry| entry.file_name() != NODE_MODULES)
            .build();
        for entry in walk {
            match entry {
                Err(error) => errors.push(error.to_string()),
                Ok(entry) => {
                    // A symbolic link is not a file of the project, and the walk does not follow it.
                    if entry
                        .file_type()
                        .is_some_and(|kind| !kind.is_dir() && !kind.is_symlink())
                    {
                        let path = entry.path();
                        files.insert(path.strip_prefix(root).unwrap_or(path).to_path_buf());
                    }
                }
            }
        }
        (
            Self {
                root: root.to_path_buf(),
                files,
            },
            errors,
        )
    }

    pub fn files(&self) -> impl Iterator<Item = &Path> {
        self.files.iter().map(PathBuf::as_path)
    }

    /// Each folder that has a file below it.
    pub fn dirs(&self) -> BTreeSet<&Path> {
        let mut dirs = BTreeSet::new();
        for path in &self.files {
            for dir in path.ancestors().skip(1) {
                if !dirs.insert(dir) {
                    break;
                }
            }
        }
        dirs
    }

    pub fn files_below(&self, dir: &Path) -> Vec<&Path> {
        let mut below = Vec::new();
        let files_from_dir = self
            .files
            .range::<Path, _>((Bound::Included(dir), Bound::Unbounded));
        for path in files_from_dir {
            if !path.starts_with(dir) {
                break;
            }
            below.push(path.as_path());
        }
        below
    }

    pub fn has_file(&self, path: &Path) -> bool {
        self.files.contains(path)
    }

    pub fn has_dir(&self, path: &Path) -> bool {
        !self.files_below(path).is_empty()
    }
}
