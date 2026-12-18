use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

pub(crate) const FILE_NAME: &str = "project-lint.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ruleset {
    Framework,
    Application,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckScope {
    All,
    Frontend,
    Backend,
}

impl CheckScope {
    pub(crate) const fn checks_fe(self) -> bool {
        matches!(self, Self::All | Self::Frontend)
    }

    pub(crate) const fn checks_be(self) -> bool {
        matches!(self, Self::All | Self::Backend)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct LintConfig {
    pub ruleset: Ruleset,
    /// The package folders. Each path is relative to the root.
    pub frontend: Vec<PathBuf>,
    pub backend: Vec<PathBuf>,
}

pub fn load_config(root: &Path) -> Result<LintConfig, String> {
    let path = root.join(FILE_NAME);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    let file = match serde_json::from_str::<LintConfigFile>(&text) {
        Ok(file) => file,
        Err(error) => return Err(format!("{FILE_NAME}: {error}")),
    };
    let ruleset = match file.ruleset.as_str() {
        "framework" => Ruleset::Framework,
        "application" => Ruleset::Application,
        _ => {
            return Err(format!("{FILE_NAME}: `{}` is not a ruleset", file.ruleset));
        }
    };
    Ok(LintConfig {
        ruleset,
        frontend: package_paths(root, &file.frontend.paths)?,
        backend: package_paths(root, &file.backend.paths)?,
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LintConfigFile {
    ruleset: String,
    frontend: PackagePathList,
    backend: PackagePathList,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PackagePathList {
    #[serde(rename = "packagePaths")]
    paths: Vec<String>,
}

fn package_paths(root: &Path, paths: &[String]) -> Result<Vec<PathBuf>, String> {
    let mut packages = Vec::new();
    for path in paths {
        packages.push(package_path(root, path)?);
    }
    Ok(packages)
}

fn package_path(root: &Path, path: &str) -> Result<PathBuf, String> {
    let relative = Path::new(path);
    if path.is_empty() || relative.is_absolute() {
        return Err(format!("{FILE_NAME}: `{path}` is not a package path"));
    }
    let mut out = PathBuf::new();
    for part in relative.components() {
        match part {
            Component::Normal(name) => out.push(name),
            Component::CurDir => {}
            Component::Prefix(_) | Component::RootDir | Component::ParentDir => return Err(format!("{FILE_NAME}: `{path}` is not a package path")),
        }
    }
    if !root.join(&out).is_dir() {
        return Err(format!("{FILE_NAME}: `{path}` is not a folder"));
    }
    Ok(out)
}
