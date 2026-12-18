// The type `{name}` is not a struct or an enum in `{path}`.
// Give the type the name of the struct or the enum of the handler file, or move it out of the service file.
// Why a lint rule: A service file has only the request and response types of its handler file, with the same names.

use std::path::PathBuf;

use syn::Item;

use crate::diagnostic::Diagnostic;
use crate::file::ts::ParsedTypeScriptFile;
use crate::file::ts::kind::TsNodeKind;
use crate::file::ts::node::{NodeIndex, TsNode};
use crate::file_tree::SourceFileIndex;
use crate::rule::Rule;
use crate::rule::check::apply_inline_suppressions;
use crate::rule::cross_file::api_service_handler_pair::ajax_pairs;

pub const RULE: Rule = Rule {
    id: "api-request-response-type-match",
    reason: Some("A service file has only the request and response types of its handler file, with the same names."),
};

pub fn diagnose(files: &SourceFileIndex, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for pair in ajax_pairs(files, srcs) {
        let types: Vec<String> = pair
            .rs
            .ast
            .items
            .iter()
            .filter_map(|item| {
                if let Item::Struct(item) = item {
                    Some(item.ident.to_string())
                } else if let Item::Enum(item) = item {
                    Some(item.ident.to_string())
                } else {
                    None
                }
            })
            .collect();
        let mut found = Vec::new();
        for (statement, node) in children(pair.ts, 0) {
            if !matches!(node.kind, TsNodeKind::Export) {
                continue;
            }
            let Some((_, declaration)) = children(pair.ts, statement).next() else {
                continue;
            };
            let (TsNodeKind::TypeDeclaration { name, .. } | TsNodeKind::Enum { name, .. }) = &declaration.kind else {
                continue;
            };
            if !types.contains(name) {
                found.push(Diagnostic::ian_project_lint(
                    pair.ts_path,
                    node.line,
                    node.column,
                    RULE,
                    format!("The type `{name}` is not a struct or an enum in `{}`.", pair.rs_path.display()),
                    "Give the type the name of the struct or the enum of the handler file, or move it out of the service file.",
                ));
            }
        }
        apply_inline_suppressions(&mut found, pair.ts_source);
        diagnostics.extend(found);
    }
    diagnostics
}

/// The nodes directly in the node at `index`, in the order of the source.
fn children(file: &ParsedTypeScriptFile, index: NodeIndex) -> impl Iterator<Item = (NodeIndex, &TsNode)> {
    let descendants = file.nodes.iter().enumerate().skip(index + 1).take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::cross_file::tests::tree_of;

    const HANDLERS: &str = "struct ClientFormRequest {}\nenum ClientKind { One }\nstruct Other;\n";

    fn problems(service: &str) -> Vec<(u32, String)> {
        let files = [("web/src/api/services/client.ts", service), ("api/src/router/api/client.rs", HANDLERS)];
        let found = diagnose(&tree_of(&files), &[PathBuf::from("web/src"), PathBuf::from("api/src")]);
        found.into_iter().map(|item| (item.line, item.problem)).collect()
    }

    #[test]
    fn a_type_of_the_handler_file_passes() {
        let service = "export interface ClientFormRequest {}\nexport enum ClientKind { One = \"one\" }\nexport type Other = string;\ninterface Local {}\n";
        assert!(problems(service).is_empty());
    }

    #[test]
    fn a_type_that_the_handler_file_does_not_have_fails() {
        let service = "export interface ClientRequest {}\nexport enum TsNodeKind { One = \"one\" }\nexport type Id = string;\n";
        assert_eq!(
            problems(service),
            [
                (1, "The type `ClientRequest` is not a struct or an enum in `api/src/router/api/client.rs`.".to_owned()),
                (2, "The type `TsNodeKind` is not a struct or an enum in `api/src/router/api/client.rs`.".to_owned()),
                (3, "The type `Id` is not a struct or an enum in `api/src/router/api/client.rs`.".to_owned()),
            ]
        );
    }
}
