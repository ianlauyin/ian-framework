// The type `{name}` in the `Json` {request} of the handler is not camelCase.
// Add `#[serde(rename_all = "camelCase")]` to the type.
// Why a lint rule: Each JSON request and response uses the same key case.

use std::collections::BTreeSet;
use std::path::PathBuf;

use syn::{Item, UseTree};

use crate::diagnostic::Diagnostic;
use crate::file::ParsedSourceFile;
use crate::file::place::strip_current_dir_components;
use crate::file_tree::SourceFileIndex;
use crate::rule::check::apply_inline_suppressions;
use crate::rule::rs::json_camel_case::{camel_case, is_router_file, json_types, local_type, report};

/// The types that a handler file imports from a file of the crate. `rule/rs/json_camel_case.rs` checks the types of the
/// handler file.
pub fn diagnose(files: &SourceFileIndex, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut reported = BTreeSet::new();
    let mut diagnostics = Vec::new();
    for (path, file) in files.files() {
        let ParsedSourceFile::Rs { rs: handlers, .. } = file else {
            continue;
        };
        if !is_router_file(path, srcs) {
            continue;
        }
        let Some(src) = srcs.iter().map(|src| strip_current_dir_components(src)).find(|src| path.starts_with(src)) else {
            continue;
        };
        for (name, response) in json_types(handlers) {
            if handlers.ast.items.iter().any(|item| local_type(item, &name).is_some()) {
                continue;
            }
            let Some(module) = handlers.ast.items.iter().find_map(|item| imported_from(item, &name)) else {
                continue;
            };
            let module: PathBuf = module.iter().collect();
            let found = [src.join(&module).with_extension("rs"), src.join(&module).join("mod.rs")].into_iter().find_map(|target| {
                let ParsedSourceFile::Rs { source, rs } = files.get(&target)? else {
                    return None;
                };
                Some((target, source, rs))
            });
            let Some((target, source, definitions)) = found else {
                continue;
            };
            let Some((attrs, ident)) = definitions.ast.items.iter().find_map(|item| local_type(item, &name)) else {
                continue;
            };
            let mut diagnostic = vec![report(&target, ident, response)];
            apply_inline_suppressions(&mut diagnostic, source);
            if !camel_case(attrs, response) && reported.insert((target, ident.to_string(), response)) {
                diagnostics.extend(diagnostic);
            }
        }
    }
    diagnostics
}

/// The module path after `crate` of the `use` that imports `name`: `["view", "client_view"]` for
/// `use crate::view::client_view::ClientView;`.
fn imported_from(item: &Item, name: &syn::Ident) -> Option<Vec<String>> {
    let Item::Use(item) = item else {
        return None;
    };
    let UseTree::Path(first) = &item.tree else {
        return None;
    };
    if first.ident != "crate" {
        return None;
    }
    let mut module = Vec::new();
    module_of(&first.tree, name, &mut module).then_some(module)
}

fn module_of(tree: &UseTree, name: &syn::Ident, module: &mut Vec<String>) -> bool {
    match tree {
        UseTree::Path(path) => {
            module.push(path.ident.to_string());
            if module_of(&path.tree, name, module) {
                return true;
            }
            module.pop();
            false
        }
        UseTree::Name(found) => found.ident == *name,
        UseTree::Rename(found) => found.rename == *name,
        UseTree::Group(group) => group.items.iter().any(|item| module_of(item, name, module)),
        UseTree::Glob(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::cross_file::tests::tree_of;

    const HANDLER: &str = "\
use crate::view::client_view::ClientView;
use crate::model::{client::ClientForm, Other};
use other_crate::Outside;

async fn list() -> Result<Json<Vec<ClientView>>, AppError> {}
async fn create(Json(form): Json<ClientForm>, Json(outside): Json<Outside>) -> Json<ClientView> {}
";

    fn problems(files: &[(&str, &str)]) -> Vec<(String, u32, String)> {
        let found = diagnose(&tree_of(files), &[PathBuf::from("api/src")]);
        found.into_iter().map(|item| (item.path.display().to_string(), item.line, item.problem)).collect()
    }

    #[test]
    fn an_imported_type_with_camel_case_passes() {
        let files = [
            ("api/src/router/api/client.rs", HANDLER),
            (
                "api/src/view/client_view.rs",
                "#[derive(Serialize)]\n#[serde(rename_all = \"camelCase\")]\npub(crate) struct ClientView {}\n",
            ),
            ("api/src/model/client/mod.rs", "#[serde(rename_all = \"camelCase\")]\npub(crate) struct ClientForm {}\n"),
        ];
        assert!(problems(&files).is_empty());
    }

    #[test]
    fn an_imported_type_with_no_camel_case_fails_one_time() {
        let files = [
            ("api/src/router/api/client.rs", HANDLER),
            ("api/src/view/client_view.rs", "#[derive(Serialize)]\npub(crate) struct ClientView {}\n"),
            (
                "api/src/model/client.rs",
                "// ian-project-lint-ignore json-camel-case: the keys are codes\npub(crate) struct ClientForm {}\n",
            ),
            ("api/src/util/list.rs", "use crate::view::client_view::ClientView;\nasync fn list() -> Json<ClientView> {}\n"),
        ];
        assert_eq!(
            problems(&files),
            [(
                "api/src/view/client_view.rs".to_owned(),
                2,
                "The type `ClientView` in the `Json` response of the handler is not camelCase.".to_owned()
            )]
        );
    }
}
