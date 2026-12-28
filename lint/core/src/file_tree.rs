use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::ops::Bound;
use std::path::Path;
use std::path::PathBuf;
use std::rc::Rc;

use ignore::WalkBuilder;

use crate::file::File;

/// A clone does not copy the files.
#[derive(Default, Clone)]
pub struct FileTree {
    pub files: BTreeMap<PathBuf, Rc<File>>,
}

impl FileTree {
    #[allow(clippy::filetype_is_file, reason = "A symbolic link is not a file of the project, and the walk does not follow it.")]
    pub fn walk(root: &Path) -> Result<Self, String> {
        let mut tree = Self::default();
        let walk = WalkBuilder::new(root).require_git(false).build();
        for entry in walk {
            let entry = entry.map_err(|error| error.to_string())?;
            if !entry.file_type().is_some_and(|kind| kind.is_file()) {
                continue;
            }
            let full = entry.path();
            let path = full.strip_prefix(root).unwrap_or(full);
            tree.files.insert(path.to_path_buf(), File::read(full, path)?.into());
        }
        Ok(tree)
    }

    pub fn files(&self) -> impl Iterator<Item = (&Path, &File)> {
        self.files.iter().map(|(path, file)| (path.as_path(), &**file))
    }

    pub fn get(&self, path: &Path) -> Option<&File> {
        self.files.get(path).map(|file| &**file)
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

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::path::PathBuf;

    use super::FileTree;

    use crate::file::File;

    #[test]
    fn files_below_gives_only_the_files_in_the_folder() {
        let paths = ["src/util/a.png", "src/util/deep/b.png", "src/util-x/c.png", "src/v.png"];
        let tree = FileTree {
            files: paths.iter().map(|path| (PathBuf::from(path), File::Image { bytes: 0 }.into())).collect(),
        };
        assert_eq!(tree.files_below(Path::new("src/util")), [Path::new("src/util/a.png"), Path::new("src/util/deep/b.png")]);
        assert_eq!(tree.files_below(Path::new("src")).len(), 4);
        assert!(tree.files_below(Path::new("test")).is_empty());

        assert!(tree.has_dir(Path::new("src/util")));
        assert!(!tree.has_dir(Path::new("src/ut")));
        assert!(tree.has_file(Path::new("src/v.png")));
        assert!(!tree.has_file(Path::new("src/util")));
        assert!(matches!(tree.get(Path::new("src/v.png")), Some(File::Image { bytes: 0 })));
        assert!(tree.get(Path::new("src/w.png")).is_none());
        assert_eq!(tree.dirs().into_iter().collect::<Vec<_>>(), ["", "src", "src/util", "src/util/deep", "src/util-x"].map(Path::new));
    }
}
