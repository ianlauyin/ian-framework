use ian_lint::rule::ts::solid_import::diagnose;

use crate::support::COMPONENT;
use crate::support::check;

#[test]
fn import_of_create_context_fails() {
    let error = "The file imports `createContext`. | Use a prop, or `PageContext` in a page.";
    assert_eq!(check(COMPONENT, diagnose, "import {createContext, Show} from \"solid-js\";"), [format!("1 {error}")]);
    assert_eq!(
        check(COMPONENT, diagnose, "import {Show} from \"solid-js\";\nimport {createContext as create} from \"solid-js\";"),
        [format!("2 {error}")]
    );
}

#[test]
fn import_of_create_store_fails() {
    assert_eq!(
        check(COMPONENT, diagnose, "import {createStore, type Store} from \"solid-js\";"),
        ["1 The file imports `createStore`. | Use `createSignal`, or `PageContext` in a page, or `Module` in a module."]
    );
}

#[test]
fn a_different_name_a_different_package_and_a_file_outside_src_pass() {
    assert!(
        check(
            COMPONENT,
            diagnose,
            "import {createSignal} from \"solid-js\";\nimport {createContext, createStore} from \"util/state\";"
        )
        .is_empty()
    );
    assert!(check("test/util/a.test.tsx", diagnose, "import {createContext, createStore} from \"solid-js\";").is_empty());
}
