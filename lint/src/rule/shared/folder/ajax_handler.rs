// The function `{name}` has no handler `{handler}` in `{path}`.
// Name the function from the handler, or add the handler to the handler file.
// Why a lint rule: The name of a call gives its handler, so the handler must be in the handler file.

use std::path::PathBuf;

use syn::Item;

use crate::diagnostic::Diagnostic;
use crate::file::case::Case;
use crate::file::ts::TsFile;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::{Node, NodeIndex};
use crate::file_tree::FileTree;
use crate::rule::Rule;
use crate::rule::check::suppress;
use crate::rule::shared::folder::ajax_pair::ajax_pairs;

pub const RULE: Rule = Rule {
    id: "ajax-handler",
    reason: Some("The name of a call gives its handler, so the handler must be in the handler file."),
};

const SUFFIX: &str = "Ajax";

pub fn diagnose(files: &FileTree, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for pair in ajax_pairs(files, srcs) {
        let prefix = Case::Camel.convert(&pair.handler_parts.join("-"));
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
            // `ajax-name` reports a name with a different start or a different end.
            let Some(tail) = name.strip_prefix(prefix.as_str()).and_then(|tail| tail.strip_suffix(SUFFIX)) else {
                continue;
            };
            let handler = if tail.is_empty() {
                pair.handler_parts.last().map_or_default(|last| last.replace('-', "_"))
            } else {
                Case::Kebab.convert(tail).replace('-', "_")
            };
            if !handlers.contains(&handler) {
                found.push(Diagnostic::ian_lint(
                    pair.ts_path,
                    statement.line,
                    statement.column,
                    RULE,
                    format!("The function `{name}` has no handler `{handler}` in `{}`.", pair.rs_path.display()),
                    "Name the function from the handler, or add the handler to the handler file.",
                ));
            }
        }
        suppress(&mut found, pair.ts_source);
        diagnostics.extend(found);
    }
    diagnostics
}

/// The nodes directly in the node at `index`, in the order of the source.
fn children(file: &TsFile, index: NodeIndex) -> impl Iterator<Item = (NodeIndex, &Node)> {
    let descendants = file.nodes.iter().enumerate().skip(index + 1).take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}

/// The name and the statement of each exported function declaration at the top level.
fn exported_functions(file: &TsFile) -> Vec<(&str, &Node)> {
    let mut functions = Vec::new();
    for (statement, node) in children(file, 0) {
        if !matches!(node.kind, Kind::Export) {
            continue;
        }
        if let Some((_, Node { kind: Kind::Function(function), .. })) = children(file, statement).next()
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
    use crate::rule::shared::folder::tests::tree_of;

    const HANDLERS: &str = "async fn list() {}\nasync fn logo_upload() {}\nfn helper() {}\nasync fn client() {}\n";

    fn problems(files: &[(&str, &str)]) -> Vec<(u32, String)> {
        let found = diagnose(&tree_of(files), &[PathBuf::from("web/src"), PathBuf::from("api/src")]);
        found.into_iter().map(|item| (item.line, item.problem)).collect()
    }

    #[test]
    fn a_function_with_a_handler_passes() {
        let service = "export function clientListAjax() {}\nexport function clientLogoUploadAjax() {}\nexport function clientAjax() {}\nfunction local() {}\n";
        let files = [("web/src/util/ajax/api/client.ts", service), ("api/src/router/api/client.rs", HANDLERS)];
        assert!(problems(&files).is_empty());
        let nested = [
            ("web/src/util/ajax/api/client/logo.ts", "export function clientLogoUploadAjax() {}\n"),
            ("api/src/router/api/client.rs", HANDLERS),
        ];
        assert!(problems(&nested).is_empty());
    }

    #[test]
    fn a_function_with_no_handler_fails() {
        let service = "\
export function clientCreateAjax() {}
export function clientHelperAjax() {}
// ian-lint-ignore ajax-handler: the handler comes later
export function clientDeleteAjax() {}
export function otherAjax() {}
";
        let files = [("web/src/util/ajax/api/client.ts", service), ("api/src/router/api/client.rs", HANDLERS)];
        assert_eq!(
            problems(&files),
            [
                (1, "The function `clientCreateAjax` has no handler `create` in `api/src/router/api/client.rs`.".to_owned()),
                (2, "The function `clientHelperAjax` has no handler `helper` in `api/src/router/api/client.rs`.".to_owned()),
            ]
        );
    }

    #[test]
    fn a_service_file_with_no_handler_file_is_not_checked() {
        let files = [("web/src/util/ajax/api/client.ts", "export function clientCreateAjax() {}\n"), ("api/src/router/api/team.rs", HANDLERS)];
        assert!(problems(&files).is_empty());
    }
}
