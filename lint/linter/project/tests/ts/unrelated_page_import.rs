use std::path::Path;

use ian_lint::rule::ts::unrelated_page_import::diagnose;
use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;

fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
    let path = Path::new(path);
    diagnose(path, &TsFile::parse(path, source).unwrap())
}

#[test]
fn a_parent_page_and_the_same_page_pass() {
    let source = "\
import {shared} from \"../shared\";
import {LoginPage} from \"../context\";
import {Form} from \"./Form\";
import {Field} from \"page/account/login/Form/Field\";
import {accountPage} from \"page/account/context\";
import {x} from \"../..\";
export * from \"../../types\";
";
    assert!(diagnostics("src/page/account/login/index.tsx", source).is_empty());
}

#[test]
fn a_child_page_and_a_different_folder_pass() {
    let source = "\
import {Detail} from \"./detail\";
import {format} from \"util/format\";
import {Card} from \"component/Card\";
import {PageContext} from \"ian-framework-fe\";
";
    assert!(diagnostics("src/page/account/index.tsx", source).is_empty());
    assert!(diagnostics("src/page/index.tsx", "import {Account} from \"./account\";\nimport {Login} from \"page/login\";\n").is_empty());
}

#[test]
fn a_component_folder_of_the_root_page_imports_each_page() {
    let source = "\
import {mainPage} from \"../context\";
import {Account} from \"../account/Main\";
const lazy = import(\"../order/detail/Main\");
";
    assert!(diagnostics("src/page/Main/Router.tsx", source).is_empty());
}

#[test]
fn a_component_folder_of_a_parent_page_passes() {
    let source = "\
import {Header} from \"../../Main/Header\";
import {Dialog} from \"page/order/Main/Dialog\";
";
    assert!(diagnostics("src/page/order/detail/Main/index.tsx", source).is_empty());
}

#[test]
fn a_component_folder_of_an_unrelated_page_fails() {
    assert_eq!(diagnostics("src/page/order/detail/Main/index.tsx", "import {Header} from \"../../list/Main/Header\";\n").len(), 1);
}

#[test]
fn a_file_outside_the_page_folder_passes() {
    assert!(diagnostics("src/component/Card/index.tsx", "import {Login} from \"page/login\";\n").is_empty());
}

#[test]
fn an_unrelated_page_fails() {
    let source = "\
import {Signup} from \"../signup/index\";
export {signupPage} from \"page/account/signup/context\";
export * from \"../../order/types\";
import type {Order} from \"page/order/types\";
const lazy = import(\"../signup/Form\");
";
    let found = diagnostics("src/page/account/login/index.tsx", source);
    let lines: Vec<_> = found.iter().map(|item| item.line).collect();
    assert_eq!(lines, [1, 2, 3, 4, 5]);
    let columns: Vec<_> = found.iter().map(|item| item.column).collect();
    assert_eq!(columns, [22, 26, 15, 26, 21]);
    assert_eq!(found[0].rule.id, "unrelated-page-import");
    assert_eq!(found[0].problem, "`../signup/index` is in a page that is not a parent or a child of this page.");
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Move the shared code to a common parent page, `component/`, or `util/`.");
}

#[test]
fn the_last_part_of_the_path_is_a_file_name() {
    let source = "\
import {shared} from \"../shared\";
import {Order} from \"page/order\";
import {Main} from \"page/order/Main\";
";
    let found = diagnostics("src/page/account/login/index.tsx", source);
    let lines: Vec<_> = found.iter().map(|item| item.line).collect();
    assert_eq!(lines, [3]);
}

#[test]
fn a_relative_path_out_of_the_src_folder_passes() {
    assert!(diagnostics("src/page/login/context.ts", "import {x} from \"../../../../page/order/types\";\n").is_empty());
}

#[test]
fn a_file_with_an_extension_is_checked() {
    let source = "import \"../shared.css\";\nimport \"../signup/index.css\";\n";
    let found = diagnostics("src/page/account/login/index.tsx", source);
    let lines: Vec<_> = found.iter().map(|item| item.line).collect();
    assert_eq!(lines, [2]);
}
