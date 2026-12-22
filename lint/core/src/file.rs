pub mod case;
pub mod css;
pub mod path;
pub mod rs;
pub mod ts;

use std::fs;
use std::path::Path;

use crate::file::css::CssFile;
use crate::file::path::Place;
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
        let file = match extension {
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "avif" | "svg" => fs::metadata(full).map(|metadata| Self::Image { bytes: metadata.len() }).map_err(|error| error.to_string()),
            // A Rust file that is not in `src` or `tests`, such as `build.rs`, is not checked.
            "rs" if !path.iter().any(|part| part == "src" || part == "tests") => Ok(Self::Other),
            "css" | "rs" | "ts" | "tsx" => fs::read_to_string(full).map_err(|error| error.to_string()).and_then(|source| Self::parse(path, source)),
            _ => Ok(Self::Other),
        };
        file.map_err(|error| format!("{}: {error}", path.display()))
    }

    /// The file of a `.css`, `.rs`, `.ts` or `.tsx` source.
    pub fn parse(path: &Path, source: String) -> Result<Self, String> {
        if path.extension().is_some_and(|extension| extension == "css") {
            let css = CssFile::parse(&source)?;
            return Ok(Self::Css { source, css });
        }
        if path.extension().is_some_and(|extension| extension == "rs") {
            let mut rs = RsFile::parse(&source)?;
            // A rule does not check a test in a source file.
            if !Place::new(path).in_folder("tests") {
                rs.remove_test_items();
            }
            return Ok(Self::Rs { source, rs });
        }
        let ts = TsFile::parse(path, &source)?;
        Ok(Self::Ts { ts: Box::new(ts) })
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::{env, fs, process};

    use super::File;

    #[test]
    fn file_is_read_by_its_extension() {
        let root = env::temp_dir().join(format!("ian-lint-file-{}", process::id()));
        fs::create_dir_all(root.join("src")).unwrap();
        let files = [
            ("a.png", "123"),
            ("a.css", ".a {}"),
            ("a.tsx", "const a = <div />;"),
            ("src/a.rs", "fn a() {}\n#[test]\nfn b() {}\n"),
            ("a.md", "# a"),
            ("bad.css", ".a {"),
            ("bad.ts", "const a = (;"),
            ("src/bad.rs", "fn ("),
            ("build.rs", "fn ("),
        ];
        for (path, text) in files {
            fs::write(root.join(path), text).unwrap();
        }
        let read = |path: &str| File::read(&root.join(path), Path::new(path));

        assert!(matches!(read("a.png"), Ok(File::Image { bytes: 3 })));
        assert!(matches!(read("a.css"), Ok(File::Css { source, css }) if source == ".a {}" && css.selectors.len() == 1));
        assert!(matches!(read("a.tsx"), Ok(File::Ts { ts }) if ts.semantic.source_text() == "const a = <div />;"));
        assert!(matches!(read("src/a.rs"), Ok(File::Rs { rs, .. }) if rs.ast.items.len() == 1));
        assert!(matches!(read("a.md"), Ok(File::Other)));
        assert_eq!(read("bad.css").err().as_deref(), Some("bad.css: a `{` is not closed"));
        assert_eq!(read("bad.ts").err().as_deref(), Some("bad.ts: The parser cannot read this file."));
        assert!(read("src/bad.rs").err().is_some_and(|error| error.starts_with("src/bad.rs: 1:4: The file does not parse")));
        assert!(matches!(read("build.rs"), Ok(File::Other)));
        assert!(read("missing.ts").err().is_some_and(|error| error.starts_with("missing.ts: ")));
        fs::remove_dir_all(root).unwrap();
    }
}
