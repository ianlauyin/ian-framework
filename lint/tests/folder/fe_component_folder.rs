use std::path::PathBuf;

use ian_lint::rule::folder::fe_component_folder::diagnose;

use crate::support::tree;

fn srcs() -> Vec<PathBuf> {
    vec![PathBuf::from("web/src")]
}

#[test]
fn a_component_folder_with_an_index_passes() {
    let files = tree(&["web/src/component/Button/index.tsx"]);
    assert!(diagnose(&files, &srcs()).is_empty());
}

#[test]
fn a_folder_that_is_not_a_component_folder_passes() {
    let files = tree(&["web/src/component/Button/index.tsx", "web/src/component/Button/asset/icon.ts", "web/src/page/login/context.ts"]);
    assert!(diagnose(&files, &srcs()).is_empty());
}

#[test]
fn a_component_folder_without_an_index_fails() {
    let files = tree(&["web/src/component/Button/Button.tsx"]);
    let found = diagnose(&files, &srcs());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].path, PathBuf::from("web/src/component/Button"));
    assert_eq!(found[0].rule.id, "component-folder");
    assert_eq!(found[0].problem, "The component folder has no `index.tsx`.");
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Add an `index.tsx` that exports the component.");
}
