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

const BACKEND: &str = "../backend";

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

    /// Adds the Rust files of the backend crate next to a frontend package, so a `fe_structure` rule can use them as the
    /// reference. No other rule of a frontend package reads a Rust file.
    pub fn add_backend(&mut self, root: &Path) -> Result<(), String> {
        let folder = root.join(BACKEND);
        if folder.is_dir() {
            let backend = Self::walk(&folder).map_err(|error| format!("{BACKEND}: {error}"))?;
            let rust = backend.files.into_iter().filter(|(_, file)| matches!(**file, File::Rs { .. }));
            self.files.extend(rust.map(|(path, file)| (Path::new(BACKEND).join(path), file)));
        }
        Ok(())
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
    use std::env;
    use std::fs;
    use std::path::Path;
    use std::path::PathBuf;
    use std::process;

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
        let tree = FileTree::walk(&root);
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
        let files = [
            (".gitignore", "node_modules/\ntarget/\n"),
            ("node_modules/pkg/a.ts", ""),
            ("src/node_modules/pkg/a.ts", ""),
            ("target/debug/a.ts", ""),
            ("src/util/x.ts", ""),
        ];
        let paths = walk("gitignore", &files).unwrap();
        assert_eq!(paths, [Path::new("src/util/x.ts")]);
    }

    #[test]
    fn walk_of_a_root_that_it_cannot_read_is_an_error() {
        let root = env::temp_dir().join("ian-lint-file-tree-does-not-exist");
        assert!(FileTree::walk(&root).is_err());
    }

    #[test]
    fn file_that_the_parser_cannot_read_stops_the_walk() {
        let error = walk("parse-error", &[("src/util/x.ts", "const a = (;"), ("src/util/y.ts", "")]).err();
        assert_eq!(error.as_deref(), Some("src/util/x.ts: The parser cannot read this file."));
    }

    #[expect(clippy::unwrap_in_result, reason = "The helper panics when it cannot remove its folder.")]
    fn frontend(name: &str, files: &[(&str, &str)]) -> Result<Vec<PathBuf>, String> {
        let project = temp_root(name, files);
        let root = project.join("frontend");
        let mut tree = FileTree::walk(&root).unwrap();
        let added = tree.add_backend(&root);
        fs::remove_dir_all(project).unwrap();
        added.map(|()| tree.files.into_keys().collect())
    }

    #[test]
    fn add_backend_adds_only_the_rust_files() {
        let files = [("frontend/src/a.ts", ""), ("backend/src/lib.rs", ""), ("backend/src/b.ts", ""), ("backend/Cargo.toml", "")];
        assert_eq!(frontend("backend", &files).unwrap(), ["../backend/src/lib.rs", "src/a.ts"].map(Path::new));
        assert_eq!(frontend("no-backend", &files[..1]).unwrap(), [Path::new("src/a.ts")]);
    }

    #[test]
    fn a_backend_file_that_the_parser_cannot_read_is_an_error() {
        let error = frontend("backend-error", &[("frontend/src/a.ts", ""), ("backend/src/lib.rs", "fn (")]).unwrap_err();
        assert!(error.starts_with("../backend: src/lib.rs"), "{error}");
    }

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
