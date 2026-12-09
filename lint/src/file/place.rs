use std::path::{Path, PathBuf};

use crate::file_tree::without_dot;

#[derive(Clone)]
pub(crate) struct Place {
    rel: PathBuf,
}

impl Place {
    pub(crate) fn new(path: &Path, srcs: &[PathBuf]) -> Self {
        let path = without_dot(path);
        let rel = srcs
            .iter()
            .filter_map(|src| {
                let src = without_dot(src);
                let rel = path.strip_prefix(&src).ok().or_else(|| {
                    path.strip_prefix(src.parent()?)
                        .ok()
                        .filter(|rel| rel.starts_with("tests"))
                })?;
                Some((src.components().count(), rel.to_path_buf()))
            })
            .max_by_key(|(depth, _)| *depth)
            .map_or_else(|| path, |(_, rel)| rel);
        Self { rel }
    }

    pub(crate) fn in_folder(&self, name: &str) -> bool {
        let mut parts = self.rel.components();
        let Some(first) = parts.next() else {
            return false;
        };
        let first = first.as_os_str();
        if parts.next().is_some() {
            first == name
        } else {
            first.to_str().and_then(|file| file.strip_suffix(".rs")) == Some(name)
        }
    }

    pub(crate) fn is_file(&self, name: &str) -> bool {
        self.rel == Path::new(name)
    }

    pub(crate) fn parts(&self) -> Vec<&str> {
        self.rel
            .components()
            .filter_map(|part| part.as_os_str().to_str())
            .collect()
    }
}
