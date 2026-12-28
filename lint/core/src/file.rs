pub mod case;
pub mod css;
pub mod path;
pub mod rs;
pub mod ts;

use std::fs;
use std::path::Path;

use crate::file::css::CssFile;
use crate::file::rs::RsFile;
use crate::file::ts::TsFile;

pub enum File {
    Image {
        bytes: u64,
    },
    Css {
        source: String,
        css: CssFile,
    },
    Rs {
        source: String,
        rs: RsFile,
    },
    Ts {
        ts: Box<TsFile>,
    },
    /// A file that no rule reads. It is in the tree so that a rule can see that the file is there.
    Other,
}

impl File {
    /// `path` is relative to the package folder, and `full` is the path that the program can open.
    pub fn read(full: &Path, path: &Path) -> Result<Self, String> {
        let extension = path.extension().and_then(|extension| extension.to_str()).unwrap_or_default();
        let source = || fs::read_to_string(full).map_err(|error| error.to_string());
        let file = match extension {
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "avif" | "svg" => fs::metadata(full).map(|metadata| Self::Image { bytes: metadata.len() }).map_err(|error| error.to_string()),
            // A Rust file that is not in `src` or `tests`, such as `build.rs`, is not checked.
            "rs" if !path.iter().any(|part| part == "src" || part == "tests") => Ok(Self::Other),
            "css" => source().and_then(|source| {
                let css = CssFile::parse(&source)?;
                Ok(Self::Css { source, css })
            }),
            "rs" => source().and_then(|source| {
                let rs = RsFile::parse(&source)?;
                Ok(Self::Rs { source, rs })
            }),
            "ts" | "tsx" => source().and_then(|source| {
                let ts = TsFile::parse(path, &source)?;
                Ok(Self::Ts { ts: Box::new(ts) })
            }),
            _ => Ok(Self::Other),
        };
        file.map_err(|error| format!("{}: {error}", path.display()))
    }

    pub const fn css(&self) -> Option<&CssFile> {
        if let Self::Css { css, .. } = self { Some(css) } else { None }
    }

    pub const fn rs(&self) -> Option<&RsFile> {
        if let Self::Rs { rs, .. } = self { Some(rs) } else { None }
    }

    pub fn ts(&self) -> Option<&TsFile> {
        if let Self::Ts { ts } = self { Some(ts) } else { None }
    }
}
