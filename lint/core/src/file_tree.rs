use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;
use std::path::{Path, PathBuf};

use ignore::WalkBuilder;

use crate::file::File;

const IGNORED: &str = "node_modules";
/// A folder with one of these files is a package or a crate.
const PACKAGE_FILES: [&str; 2] = ["package.json", "Cargo.toml"];

#[derive(Default)]
pub struct FileTree {
    pub files: BTreeMap<PathBuf, File>,
}

impl FileTree {
    /// The files below `folder`. Each path is relative to `root`, so a folder next to the root gives paths that start
    /// with `..`. The walk obeys the ignore files. It skips each `node_modules` folder, and each folder below `folder`
    /// that is a package or a crate of its own.
    #[allow(clippy::filetype_is_file, reason = "A symbolic link is not a file of the project, and the walk does not follow it.")]
    pub fn walk(root: &Path, folder: &Path) -> Result<Self, String> {
        let mut tree = Self::default();
        let walk = WalkBuilder::new(folder)
            .require_git(false)
            .filter_entry(|entry| entry.file_name() != IGNORED && (entry.depth() == 0 || !PACKAGE_FILES.iter().any(|file| entry.path().join(file).is_file())))
            .build();
        for entry in walk {
            let entry = entry.map_err(|error| error.to_string())?;
            if !entry.file_type().is_some_and(|kind| kind.is_file()) {
                continue;
            }
            let full = entry.path();
            let path = full.strip_prefix(root).unwrap_or(full);
            tree.files.insert(path.to_path_buf(), File::read(full, path)?);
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

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::{env, fs, process};

    use super::FileTree;
    use crate::file::File;

    /// A new folder for one test, with a file for each path and text.
    fn temp_root(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let root = env::temp_dir().join(format!("ian-lint-file-tree-{name}-{}", process::id()));
        for (path, text) in files {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        root
    }

    #[expect(clippy::unwrap_in_result, reason = "The helper panics when it cannot remove its folder.")]
    fn walk(name: &str, files: &[(&str, &str)]) -> Result<Vec<PathBuf>, String> {
        let root = temp_root(name, files);
        let tree = FileTree::walk(&root, &root);
        fs::remove_dir_all(root).unwrap();
        tree.map(|tree| tree.files.into_keys().collect())
    }

    #[test]
    fn walk_keeps_each_file_with_its_path_from_the_root() {
        let paths = walk("kinds", &[("src/a.ts", ""), ("src/b.css", ""), ("public/c.png", ""), ("README.md", ""), ("package.json", "{}")]).unwrap();
        assert_eq!(paths, ["README.md", "package.json", "public/c.png", "src/a.ts", "src/b.css"].map(Path::new));
    }

    #[test]
    fn walk_obeys_gitignore_without_a_git_folder() {
        let paths = walk("gitignore", &[(".gitignore", "node_modules/\n"), ("node_modules/pkg/src/a.ts", ""), ("src/util/x.ts", "")]).unwrap();
        assert_eq!(paths, [Path::new("src/util/x.ts")]);
    }

    #[test]
    fn walk_skips_each_node_modules_folder() {
        let paths = walk("node-modules", &[("node_modules/pkg/a.ts", ""), ("src/node_modules/pkg/a.ts", ""), ("src/util/x.ts", "")]).unwrap();
        assert_eq!(paths, [Path::new("src/util/x.ts")]);
    }

    #[test]
    fn walk_skips_a_package_and_a_crate_below_the_root() {
        let files = [
            ("Cargo.toml", ""),
            ("src/lib.rs", ""),
            ("macros/Cargo.toml", ""),
            ("macros/src/lib.rs", ""),
            ("demo/package.json", "{}"),
            ("demo/src/a.ts", ""),
        ];
        let paths = walk("nested", &files).unwrap();
        assert_eq!(paths, ["Cargo.toml", "src/lib.rs"].map(Path::new));
    }

    #[test]
    fn walk_of_a_folder_next_to_the_root_keeps_the_paths_from_the_root() {
        let root = temp_root("sibling", &[("frontend/src/a.ts", ""), ("backend/Cargo.toml", ""), ("backend/src/lib.rs", "")]);
        let frontend = root.join("frontend");
        let tree = FileTree::walk(&frontend, &frontend.join("../backend"));
        fs::remove_dir_all(root).unwrap();
        let paths: Vec<PathBuf> = tree.unwrap().files.into_keys().collect();
        assert_eq!(paths, ["../backend/Cargo.toml", "../backend/src/lib.rs"].map(Path::new));
    }

    #[test]
    fn walk_of_a_root_that_it_cannot_read_is_an_error() {
        let root = env::temp_dir().join("ian-lint-file-tree-does-not-exist");
        assert!(FileTree::walk(&root, &root).is_err());
    }

    #[test]
    fn file_that_the_parser_cannot_read_stops_the_walk() {
        let error = walk("parse-error", &[("src/util/x.ts", "const a = (;"), ("src/util/y.ts", "")]).err();
        assert_eq!(error.as_deref(), Some("src/util/x.ts: The parser cannot read this file."));
    }

    #[test]
    fn files_below_gives_only_the_files_in_the_folder() {
        let paths = ["src/util/a.png", "src/util/deep/b.png", "src/util-x/c.png", "src/v.png"];
        let tree = FileTree {
            files: paths.iter().map(|path| (PathBuf::from(path), File::Image { bytes: 0 })).collect(),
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
