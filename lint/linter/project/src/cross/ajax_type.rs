use std::path::PathBuf;

use oxc_ast::ast::{Declaration, Statement};
use syn::Item;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::lint_ignore::filter_diagnostics;
use ian_lint_core::lint::rule::Rule;

use crate::cross::ajax_pair::ajax_pairs;

pub const RULE: Rule = Rule {
    id: "ajax-type",
    reason: Some("A service file has only the request and response types of its handler file, with the same names."),
};

pub fn diagnose(files: &FileTree, srcs: &[PathBuf]) -> Vec<Diagnostic> {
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
        for statement in &pair.ts.semantic.nodes().program().body {
            let Statement::ExportDeclaration(export) = statement else { continue };
            let id = if let Declaration::TSTypeAliasDeclaration(alias) = &export.declaration {
                &alias.id
            } else if let Declaration::TSInterfaceDeclaration(interface) = &export.declaration {
                &interface.id
            } else if let Declaration::TSEnumDeclaration(declaration) = &export.declaration {
                &declaration.id
            } else {
                continue;
            };
            let name = id.name.as_str();
            if !types.iter().any(|item| item == name) {
                let (line, column) = pair.ts.position(export.span.start);
                found.push(Diagnostic::ian_lint(
                    pair.ts_path,
                    line,
                    column,
                    RULE,
                    format!("The type `{name}` is not a struct or an enum in `{}`.", pair.rs_path.display()),
                    "Give the type the name of the struct or the enum of the handler file, or move it out of the service file.",
                ));
            }
        }
        diagnostics.extend(filter_diagnostics(found, pair.ts.semantic.source_text()));
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::diagnose;
    use crate::folder::tests::tree_of;

    const HANDLERS: &str = "struct ClientFormRequest {}\nenum ClientKind { One }\nstruct Other;\n";

    fn problems(service: &str) -> Vec<(u32, String)> {
        let files = [("web/src/util/ajax/api/client.ts", service), ("api/src/router/api/client.rs", HANDLERS)];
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
        let service = "export interface ClientRequest {}\nexport enum Kind { One = \"one\" }\nexport type Id = string;\n";
        assert_eq!(
            problems(service),
            [
                (1, "The type `ClientRequest` is not a struct or an enum in `api/src/router/api/client.rs`.".to_owned()),
                (2, "The type `Kind` is not a struct or an enum in `api/src/router/api/client.rs`.".to_owned()),
                (3, "The type `Id` is not a struct or an enum in `api/src/router/api/client.rs`.".to_owned()),
            ]
        );
    }

    #[test]
    fn an_ignore_comment_stops_the_rule_and_the_diagnostic_is_at_the_export() {
        let service = "// ian-lint-ignore --rule ajax-type: the type comes later\nexport type Id = string;\n  export interface ClientRequest {}\n";
        let files = [("src/util/ajax/api/client.ts", service), ("../backend/src/router/api/client.rs", HANDLERS)];
        let found = diagnose(&tree_of(&files), &[PathBuf::from("src"), PathBuf::from("../backend/src")]);
        let places: Vec<_> = found.iter().map(|item| (item.path.to_str(), item.line, item.column)).collect();
        assert_eq!(places, [(Some("src/util/ajax/api/client.ts"), 3, 3)]);
    }
}
