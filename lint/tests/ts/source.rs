use std::path::{Path, PathBuf};

use ian_lint::diagnostic::Diagnostic;
use ian_lint::file::ts::TsFile;
use ian_lint::file::ts::declared::Declared;
use ian_lint::file::ts::kind::Kind;
use ian_lint::rule::ts::Diagnose;

pub(crate) fn with_source(path: &Path, source: &str, diagnose: Diagnose) -> Vec<Diagnostic> {
    with_srcs(path, source, &[], diagnose)
}

pub(crate) fn with_srcs(
    path: &Path,
    source: &str,
    srcs: &[PathBuf],
    diagnose: Diagnose,
) -> Vec<Diagnostic> {
    let file = TsFile::parse(path, source).expect("the source is parsed");
    diagnose(path, &file, srcs)
}

#[test]
fn array_declaration_keeps_the_position_of_each_name() {
    let file = TsFile::parse(
        Path::new("example.ts"),
        "const [first, , { nested }, last] = values;",
    )
    .expect("the source is parsed");
    let names = file.nodes.iter().find_map(|node| match &node.kind {
        Kind::Declarator {
            declared: Declared::Array(names),
            ..
        } => Some(names.as_slice()),
        _ => None,
    });

    assert_eq!(
        names,
        Some([Some("first"), None, None, Some("last")].as_slice())
    );
}
