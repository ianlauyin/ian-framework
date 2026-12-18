use std::path::{Component, Path, PathBuf};

#[derive(Clone)]
pub(crate) struct PackageRelativePath {
    relative_path: PathBuf,
}

impl PackageRelativePath {
    pub(crate) fn new(path: &Path, srcs: &[PathBuf]) -> Self {
        let path = strip_current_dir_components(path);
        let relative_path = srcs
            .iter()
            .filter_map(|src| {
                let src = strip_current_dir_components(src);
                let relative_path = path
                    .strip_prefix(&src)
                    .ok()
                    .or_else(|| path.strip_prefix(src.parent()?).ok().filter(|relative_path| relative_path.starts_with("tests")))?;
                Some((src.components().count(), relative_path.to_path_buf()))
            })
            .max_by_key(|(depth, _)| *depth)
            .map_or_else(|| path, |(_, relative_path)| relative_path);
        Self { relative_path }
    }

    pub(crate) fn in_folder(&self, name: &str) -> bool {
        let mut parts = self.relative_path.components();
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
        self.relative_path == Path::new(name)
    }

    pub(crate) fn parts(&self) -> Vec<&str> {
        self.relative_path.components().filter_map(|part| part.as_os_str().to_str()).collect()
    }
}

pub(crate) fn file_name(path: &Path) -> &str {
    path.file_name().and_then(|name| name.to_str()).unwrap_or("")
}

pub(crate) fn in_src(path: &Path, srcs: &[PathBuf]) -> bool {
    let path = strip_current_dir_components(path);
    srcs.iter().any(|src| path.starts_with(strip_current_dir_components(src)))
}

pub(crate) fn in_tests(path: &Path, srcs: &[PathBuf]) -> bool {
    let path = strip_current_dir_components(path);
    srcs.iter()
        .filter_map(|src| strip_current_dir_components(src).parent().map(|package| package.join("tests")))
        .any(|tests| path.starts_with(tests))
}

pub(crate) fn src_folders(packages: &[PathBuf]) -> Vec<PathBuf> {
    packages.iter().map(|package| package.join("src")).collect()
}

fn in_package(path: &Path, srcs: &[PathBuf]) -> bool {
    in_src(path, srcs) || in_tests(path, srcs)
}

pub(crate) fn is_ts_name(name: &str) -> bool {
    (name.ends_with(".ts") || name.ends_with(".tsx")) && !name.ends_with(".d.ts")
}

pub(crate) fn is_style_file(path: &Path, srcs: &[PathBuf]) -> bool {
    in_package(path, srcs) && file_name(path).ends_with(".css")
}

pub(crate) fn is_frontend_source(path: &Path, srcs: &[PathBuf]) -> bool {
    (in_package(path, srcs) && is_ts_name(file_name(path))) || is_style_file(path, srcs)
}

pub(crate) fn is_rust_source(path: &Path, srcs: &[PathBuf]) -> bool {
    in_package(path, srcs) && file_name(path).ends_with(".rs")
}

pub(crate) fn strip_current_dir_components(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        if !matches!(part, Component::CurDir) {
            out.push(part);
        }
    }
    out
}
