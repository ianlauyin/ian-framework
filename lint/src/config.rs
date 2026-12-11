use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

pub(crate) const FILE_NAME: &str = "lint.config.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ruleset {
    Framework,
    Project,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    All,
    Fe,
    Be,
}

impl Side {
    pub(crate) const fn checks_fe(self) -> bool {
        matches!(self, Self::All | Self::Fe)
    }

    pub(crate) const fn checks_be(self) -> bool {
        matches!(self, Self::All | Self::Be)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    pub ruleset: Ruleset,
    /// The package folders. Each path is relative to the root.
    pub fe: Vec<PathBuf>,
    pub be: Vec<PathBuf>,
}

pub fn load(root: &Path) -> Result<Config, String> {
    let path = root.join(FILE_NAME);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    let file = match serde_json::from_str::<File>(&text) {
        Ok(file) => file,
        Err(error) => return Err(format!("{FILE_NAME}: {error}")),
    };
    let ruleset = match file.ruleset.as_str() {
        "framework" => Ruleset::Framework,
        "project" => Ruleset::Project,
        _ => {
            return Err(format!("{FILE_NAME}: `{}` is not a ruleset", file.ruleset));
        }
    };
    Ok(Config {
        ruleset,
        fe: package_paths(root, &file.fe.paths)?,
        be: package_paths(root, &file.be.paths)?,
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    ruleset: String,
    fe: Paths,
    be: Paths,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Paths {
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
