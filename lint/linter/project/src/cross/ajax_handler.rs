use std::path::PathBuf;

use oxc_ast::ast::{Declaration, Statement};
use syn::Item;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::case::Case;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::lint_ignore::filter_diagnostics;
use ian_lint_core::lint::rule::Rule;

use crate::cross::ajax_pair::ajax_pairs;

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
        for statement in &pair.ts.semantic.nodes().program().body {
            let Statement::ExportDeclaration(export) = statement else { continue };
            let Declaration::FunctionDeclaration(function) = &export.declaration else { continue };
            let Some(name) = function.id.as_ref().map(|id| id.name.as_str()) else { continue };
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
                let (line, column) = pair.ts.position(export.span.start);
                found.push(Diagnostic::ian_lint(
                    pair.ts_path,
                    line,
                    column,
                    RULE,
                    format!("The function `{name}` has no handler `{handler}` in `{}`.", pair.rs_path.display()),
                    "Name the function from the handler, or add the handler to the handler file.",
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
// ian-lint-ignore --rule ajax-handler: the handler comes later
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

    #[test]
    fn the_diagnostic_is_at_the_export_of_the_function() {
        let service = "const local = 1;\n  export function clientCreateAjax() {}\nexport const clientDeleteAjax = () => {};\n";
        let files = [("src/util/ajax/api/client.ts", service), ("../backend/src/router/api/client.rs", HANDLERS)];
        let found = diagnose(&tree_of(&files), &[PathBuf::from("src"), PathBuf::from("../backend/src")]);
        let places: Vec<_> = found.iter().map(|item| (item.path.to_str(), item.line, item.column)).collect();
        assert_eq!(places, [(Some("src/util/ajax/api/client.ts"), 2, 3)]);
    }
}
