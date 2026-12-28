use std::env;
use std::fs;
use std::path::Path;
use std::process;

use ian_lint_core::file::File;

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
    assert!(matches!(read("src/a.rs"), Ok(File::Rs { rs, .. }) if rs.modules().next().unwrap().len() == 1));
    assert!(matches!(read("a.md"), Ok(File::Other)));
    assert_eq!(read("bad.css").err().as_deref(), Some("bad.css: a `{` is not closed"));
    assert_eq!(read("bad.ts").err().as_deref(), Some("bad.ts: The parser cannot read this file."));
    assert!(read("src/bad.rs").err().is_some_and(|error| error.starts_with("src/bad.rs: 1:4: The file does not parse")));
    assert!(matches!(read("build.rs"), Ok(File::Other)));
    assert!(read("missing.ts").err().is_some_and(|error| error.starts_with("missing.ts: ")));
    fs::remove_dir_all(root).unwrap();
}
