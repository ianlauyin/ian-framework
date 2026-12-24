use std::collections::BTreeSet;
use std::path::Path;
use std::path::PathBuf;

use syn::Item;
use syn::UseTree;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::File;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::lint_ignore::filter_diagnostics;

use crate::rs::json_camel_case::camel_case;
use crate::rs::json_camel_case::is_router_file;
use crate::rs::json_camel_case::json_types;
use crate::rs::json_camel_case::local_type;
use crate::rs::json_camel_case::report;

/// The types that a handler file imports from a file of the crate. `rs/json_camel_case.rs` checks the types of the
/// handler file.
pub fn diagnose(_root: &Path, files: &FileTree) -> Vec<Diagnostic> {
    let src = Path::new("src");
    let mut reported = BTreeSet::new();
    let mut diagnostics = Vec::new();
    for (path, file) in files.files() {
        let File::Rs { rs: handlers, .. } = file else {
            continue;
        };
        if !path.starts_with(src) || !is_router_file(path) {
            continue;
        }
        for (name, response) in json_types(handlers) {
            if handlers.items().iter().any(|item| local_type(item, &name).is_some()) {
                continue;
            }
            let Some(module) = handlers.items().iter().find_map(|item| imported_from(item, &name)) else {
                continue;
            };
            let module: PathBuf = module.iter().collect();
            let found = [src.join(&module).with_extension("rs"), src.join(&module).join("mod.rs")].into_iter().find_map(|target| {
                let File::Rs { source, rs } = files.get(&target)? else {
                    return None;
                };
                Some((target, source, rs))
            });
            let Some((target, source, definitions)) = found else {
                continue;
            };
            let Some((attrs, ident)) = definitions.items().iter().find_map(|item| local_type(item, &name)) else {
                continue;
            };
            if camel_case(attrs, response) {
                continue;
            }
            // The core does not apply the ignore comments to the diagnostics of a structure rule.
            let diagnostic = filter_diagnostics(vec![report(&target, ident, response)], source);
            if reported.insert((target, ident.to_string(), response)) {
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

    use crate::tests::tree_of;

    const HANDLER: &str = "\
use crate::view::client_view::ClientView;
use crate::model::{client::ClientForm, Other};
use other_crate::Outside;

async fn list() -> Result<Json<Vec<ClientView>>, Exception> {}
async fn create(Json(form): Json<ClientForm>, Json(outside): Json<Outside>) -> Json<ClientView> {}
";

    fn problems(files: &[(&str, &str)]) -> Vec<(String, u32, String)> {
        let found = diagnose(Path::new(""), &tree_of(files));
        found.into_iter().map(|item| (item.path.display().to_string(), item.line, item.problem)).collect()
    }

    #[test]
    fn an_imported_type_with_camel_case_passes() {
        let files = [
            ("src/router/api/client.rs", HANDLER),
            (
                "src/view/client_view.rs",
                "#[derive(Serialize)]\n#[serde(rename_all = \"camelCase\")]\npub(crate) struct ClientView {}\n",
            ),
            ("src/model/client/mod.rs", "#[serde(rename_all = \"camelCase\")]\npub(crate) struct ClientForm {}\n"),
        ];
        assert!(problems(&files).is_empty());
    }

    #[test]
    fn an_imported_type_with_no_camel_case_fails_one_time() {
        let files = [
            ("src/router/api/client.rs", HANDLER),
            ("src/view/client_view.rs", "#[derive(Serialize)]\npub(crate) struct ClientView {}\n"),
            (
                "src/model/client.rs",
                "// ian-lint-ignore --rule json-camel-case: the keys are codes\npub(crate) struct ClientForm {}\n",
            ),
            ("src/util/list.rs", "use crate::view::client_view::ClientView;\nasync fn list() -> Json<ClientView> {}\n"),
        ];
        assert_eq!(
            problems(&files),
            [(
                "src/view/client_view.rs".to_owned(),
                2,
                "The type `ClientView` in the `Json` response of the handler is not camelCase.".to_owned()
            )]
        );
    }
}
