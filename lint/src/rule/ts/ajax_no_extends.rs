// A class or an interface in an ajax file uses `extends`.
// Write the members out in full.
// Why a lint rule: An ajax file shows the whole request and response in one place, and `extends` hides part of it.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::ts::TsFile;
use crate::file::ts::kind::Kind;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "ajax-no-extends",
    reason: "An ajax file shows the whole request and response in one place, and `extends` hides part of it.",
};

const FIX: &str = "Write the members out in full.";

pub fn diagnose(path: &Path, file: &TsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = Place::new(path, srcs);
    if !matches!(&*place.parts(), ["util", "ajax", _, ..]) {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for node in &file.nodes {
        match node.kind {
            Kind::Class {
                has_extends: true, ..
            } => diagnostics.push(Diagnostic::new(
                path,
                node.line,
                node.column,
                RULE,
                "A class uses `extends`.",
                FIX,
            )),
            Kind::TypeDeclaration {
                name,
                extends: Some(extends),
                ..
            } => {
                diagnostics.push(Diagnostic::new(
                    path,
                    extends.0,
                    extends.1,
                    RULE,
                    format!("The interface `{name}` uses `extends`."),
                    FIX,
                ));
            }
            _ => {}
        }
    }
    diagnostics
}
