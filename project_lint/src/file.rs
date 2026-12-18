pub mod case;
pub mod css;
pub(crate) mod place;
pub mod rs;
pub mod ts;

use std::fs;
use std::path::{Path, PathBuf};

use crate::file::css::CssFile;
use crate::file::place::{PackageRelativePath, file_name, is_frontend_source, is_rust_source};
use crate::file::rs::ParsedRustFile;
use crate::file::ts::ParsedTypeScriptFile;

/// A file of a format that a rule reads, parsed.
pub enum ParsedSourceFile {
    Css { source: String, css: CssFile },
    Rs { source: String, rs: ParsedRustFile },
    Ts { source: String, ts: ParsedTypeScriptFile },
}

impl ParsedSourceFile {
    /// `fe` and `be` have the src folders of each side. `None` for a file that no rule reads. The error is for a file
    /// that this program cannot read or parse.
    pub fn read_and_parse(root: &Path, path: &Path, fe: &[PathBuf], be: &[PathBuf]) -> Option<Result<Self, String>> {
        let full = root.join(path);
        let file = if is_frontend_source(path, fe) {
            fs::read_to_string(full).map_err(|error| error.to_string()).and_then(|source| {
                if file_name(path).ends_with(".css") {
                    let css = CssFile::parse(&source)?;
                    Ok(Self::Css { source, css })
                } else {
                    let ts = ParsedTypeScriptFile::parse(path, &source)?;
                    Ok(Self::Ts { source, ts })
                }
            })
        } else if is_rust_source(path, be) {
            fs::read_to_string(full).map_err(|error| error.to_string()).and_then(|source| {
                let mut rs = ParsedRustFile::parse(&source)?;
                if !PackageRelativePath::new(path, be).in_folder("tests") {
                    rs.remove_test_items();
                }
                Ok(Self::Rs { source, rs })
            })
        } else {
            return None;
        };
        Some(file.map_err(|error| format!("{}: {error}", path.display())))
    }
}
