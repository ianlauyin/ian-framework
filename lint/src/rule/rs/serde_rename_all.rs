// The type `{name}` has `Serialize` or `Deserialize` and no `rename_all`.
// Add `#[serde(rename_all = "...")]` to the type.
// Why a lint rule: The case of each key and each value in the data is a decision that the type shows.

use std::path::{Path, PathBuf};

use proc_macro2::{TokenStream, TokenTree};
use syn::{Attribute, Fields, Item, Meta};

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "serde-rename-all",
    reason: Some("The case of each key and each value in the data is a decision that the type shows."),
};

const DERIVES: &[&str] = &["Serialize", "Deserialize"];

pub fn diagnose(path: &Path, file: &RsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if Place::new(path, srcs).in_folder("tests") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    walk(&file.ast.items, path, &mut diagnostics);
    diagnostics
}

fn walk(items: &[Item], path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    for item in items {
        // A struct with no named field has no key.
        let (attrs, ident) = if let Item::Struct(found) = item
            && matches!(found.fields, Fields::Named(_))
        {
            (&found.attrs, &found.ident)
        } else if let Item::Enum(found) = item {
            (&found.attrs, &found.ident)
        } else {
            if let Item::Mod(module) = item
                && let Some((_, nested)) = &module.content
            {
                walk(nested, path, diagnostics);
            }
            continue;
        };
        if has_ident(attrs, "derive", DERIVES) && !has_ident(attrs, "serde", &["rename_all"]) {
            let (line, column) = position(ident.span());
            diagnostics.push(Diagnostic::ian_lint(
                path,
                line,
                column,
                RULE,
                format!("The type `{ident}` has `Serialize` or `Deserialize` and no `rename_all`."),
                "Add `#[serde(rename_all = \"...\")]` to the type.",
            ));
        }
    }
}

/// An attribute with the name `attr` has one of `names` at the top level of its list.
fn has_ident(attrs: &[Attribute], attr: &str, names: &[&str]) -> bool {
    attrs.iter().filter(|found| found.path().is_ident(attr)).any(|found| {
        let Meta::List(list) = &found.meta else {
            return false;
        };
        idents(list.tokens.clone()).iter().any(|ident| names.contains(&ident.as_str()))
    })
}

fn idents(tokens: TokenStream) -> Vec<String> {
    tokens
        .into_iter()
        .filter_map(|tree| if let TokenTree::Ident(ident) = tree { Some(ident.to_string()) } else { None })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::rs::tests::with_source;

    #[test]
    fn a_type_with_rename_all_or_with_no_key_passes() {
        let source = "\
#[derive(Debug, Serialize)]
#[serde(rename_all = \"camelCase\")]
struct View { client_id: u32 }

#[derive(serde::Deserialize)]
#[serde(tag = \"type\", rename_all(deserialize = \"snake_case\"))]
enum Plan { Life, Medical }

#[derive(Serialize)]
struct Id(u32);

#[derive(Debug)]
struct Plain { client_id: u32 }
";
        assert!(with_source(Path::new("api/src/view/client_view.rs"), source, &[PathBuf::from("api/src")], diagnose).is_empty());
    }

    #[test]
    fn a_type_with_no_rename_all_fails() {
        let source = "\
#[derive(Serialize)]
struct View { id: u32 }

mod inner {
    #[derive(Debug, serde::Deserialize)]
    #[serde(default)]
    enum Plan { Life }
}
";
        let srcs = [PathBuf::from("api/src")];
        let found = with_source(Path::new("api/src/view/client_view.rs"), source, &srcs, diagnose);
        let problems: Vec<_> = found.iter().map(|item| (item.line, item.problem.as_str())).collect();
        assert_eq!(
            problems,
            [
                (2, "The type `View` has `Serialize` or `Deserialize` and no `rename_all`."),
                (7, "The type `Plan` has `Serialize` or `Deserialize` and no `rename_all`."),
            ]
        );
        assert_eq!(found[0].rule.id, "serde-rename-all");
        assert!(with_source(Path::new("api/tests/app.rs"), source, &srcs, diagnose).is_empty());
    }
}
