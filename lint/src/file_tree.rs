use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;
use std::path::{Path, PathBuf};

use ignore::WalkBuilder;

use crate::file::File;

const IGNORED: &str = "node_modules";

/// The files below the root that a rule reads, parsed, without the `IGNORED` folders. Each path is relative to the root.
#[derive(Default)]
pub struct FileTree {
    pub files: BTreeMap<PathBuf, File>,
}

impl FileTree {
    /// `fe` and `be` have the src folders of each side. The error is for the first file that this program cannot read
    /// or parse.
    #[allow(clippy::filetype_is_file, reason = "A symbolic link is not a file of the project, and the walk does not follow it.")]
    pub fn walk(root: &Path, fe: &[PathBuf], be: &[PathBuf]) -> Result<Self, String> {
        let mut tree = Self::default();
        let walk = WalkBuilder::new(root).require_git(false).filter_entry(|entry| entry.file_name() != IGNORED).build();
        for entry in walk {
            let entry = entry.map_err(|error| error.to_string())?;
            if !entry.file_type().is_some_and(|kind| kind.is_file()) {
                continue;
            }
            let path = entry.path();
            let path = path.strip_prefix(root).unwrap_or(path);
            if let Some(file) = File::read(root, path, fe, be) {
                tree.files.insert(path.to_path_buf(), file?);
            }
        }
        Ok(tree)
    }

    pub fn files(&self) -> impl Iterator<Item = (&Path, &File)> {
        self.files.iter().map(|(path, file)| (path.as_path(), file))
    }

    pub fn get(&self, path: &Path) -> Option<&File> {
        self.files.get(path)
    }

    /// Each folder that has a file below it.
    pub fn dirs(&self) -> BTreeSet<&Path> {
        let mut dirs = BTreeSet::new();
        for path in self.files.keys() {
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
        let files_from_dir = self.files.range::<Path, _>((Bound::Included(dir), Bound::Unbounded));
        for (path, _) in files_from_dir {
            if !path.starts_with(dir) {
                break;
            }
            below.push(path.as_path());
        }
        below
    }

    pub fn has_file(&self, path: &Path) -> bool {
        self.files.contains_key(path)
    }

    pub fn has_dir(&self, path: &Path) -> bool {
        !self.files_below(path).is_empty()
    }
}
