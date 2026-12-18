// The function `{name}` has no handler `{handler}` in `{path}`.
// Name the function from the handler, or add the handler to the handler file.
// Why a lint rule: The name of a call gives its handler, so the handler must be in the handler file.

use std::path::PathBuf;

use syn::Item;

use crate::diagnostic::Diagnostic;
use crate::file::case::NameCase;
use crate::file::ts::ParsedTypeScriptFile;
use crate::file::ts::kind::TsNodeKind;
use crate::file::ts::node::{NodeIndex, TsNode};
use crate::file_tree::SourceFileIndex;
use crate::rule::Rule;
use crate::rule::check::apply_inline_suppressions;
use crate::rule::cross_file::api_service_handler_pair::ajax_pairs;

pub const RULE: Rule = Rule {
    id: "api-service-handler-match",
    reason: Some("The name of a call gives its handler, so the handler must be in the handler file."),
};

const SUFFIX: &str = "Request";

pub fn diagnose(files: &SourceFileIndex, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for pair in ajax_pairs(files, srcs) {
        let prefix = NameCase::LowerCamel.convert(&pair.handler_parts.join("-"));
        let handlers: Vec<String> = pair
            .rs
            .ast
            .items
            .iter()
            .filter_map(|item| if let Item::Fn(function) = item { Some(function) } else { None })
            .filter(|function| function.sig.asyncness.is_some())
            .map(|function| function.sig.ident.to_string())
            .collect();
        let mut found = Vec::new();
        for (name, statement) in exported_functions(pair.ts) {
            // `api-service-function-name` reports a name with a different start or a different end.
            let Some(tail) = name.strip_prefix(prefix.as_str()).and_then(|tail| tail.strip_suffix(SUFFIX)) else {
                continue;
            };
            let handler = if tail.is_empty() {
                pair.handler_parts.last().map_or_default(|last| last.replace('-', "_"))
            } else {
                NameCase::KebabCase.convert(tail).replace('-', "_")
            };
            if !handlers.contains(&handler) {
                found.push(Diagnostic::ian_project_lint(
                    pair.ts_path,
                    statement.line,
                    statement.column,
                    RULE,
                    format!("The function `{name}` has no handler `{handler}` in `{}`.", pair.rs_path.display()),
                    "Name the function from the handler, or add the handler to the handler file.",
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

/// The name and the statement of each exported function declaration at the top level.
fn exported_functions(file: &ParsedTypeScriptFile) -> Vec<(&str, &TsNode)> {
    let mut functions = Vec::new();
    for (statement, node) in children(file, 0) {
        if !matches!(node.kind, TsNodeKind::Export) {
            continue;
        }
        if let Some((
            _,
            TsNode {
                kind: TsNodeKind::Function(function), ..
            },
        )) = children(file, statement).next()
            && let Some(name) = function.name.as_ref().filter(|_| !function.is_arrow)
        {
            functions.push((name.text.as_str(), node));
        }
    }
    functions
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::cross_file::tests::tree_of;

    const HANDLERS: &str = "async fn list() {}\nasync fn logo_upload() {}\nfn helper() {}\nasync fn client() {}\n";

    fn problems(files: &[(&str, &str)]) -> Vec<(u32, String)> {
        let found = diagnose(&tree_of(files), &[PathBuf::from("web/src"), PathBuf::from("api/src")]);
        found.into_iter().map(|item| (item.line, item.problem)).collect()
    }

    #[test]
    fn a_function_with_a_handler_passes() {
        let service = "export function clientListRequest() {}\nexport function clientLogoUploadRequest() {}\nexport function clientRequest() {}\nfunction local() {}\n";
        let files = [("web/src/api/services/client.ts", service), ("api/src/router/api/client.rs", HANDLERS)];
        assert!(problems(&files).is_empty());
        let nested = [
            ("web/src/api/services/client/logo.ts", "export function clientLogoUploadRequest() {}\n"),
            ("api/src/router/api/client.rs", HANDLERS),
        ];
        assert!(problems(&nested).is_empty());
    }

    #[test]
    fn a_function_with_no_handler_fails() {
        let service = "\
export function clientCreateRequest() {}
export function clientHelperRequest() {}
// ian-project-lint-ignore api-service-handler-match: the handler comes later
export function clientDeleteRequest() {}
export function otherRequest() {}
";
        let files = [("web/src/api/services/client.ts", service), ("api/src/router/api/client.rs", HANDLERS)];
        assert_eq!(
            problems(&files),
            [
                (1, "The function `clientCreateRequest` has no handler `create` in `api/src/router/api/client.rs`.".to_owned()),
                (2, "The function `clientHelperRequest` has no handler `helper` in `api/src/router/api/client.rs`.".to_owned()),
            ]
        );
    }

    #[test]
    fn a_service_file_with_no_handler_file_is_not_checked() {
        let files = [
            ("web/src/api/services/client.ts", "export function clientCreateRequest() {}\n"),
            ("api/src/router/api/team.rs", HANDLERS),
        ];
        assert!(problems(&files).is_empty());
    }
}
