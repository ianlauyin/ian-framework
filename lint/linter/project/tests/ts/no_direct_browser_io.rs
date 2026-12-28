use std::path::Path;

use ian_lint::rule::ts::no_direct_browser_io::diagnose;
use ian_lint_core::file::ts::TsFile;

fn problems(path: &str, source: &str) -> Vec<(u32, String)> {
    let path = Path::new(path);
    let found = diagnose(path, &TsFile::parse(path, source).unwrap());
    found.into_iter().map(|item| (item.line, item.problem)).collect()
}

const SOURCE: &str = "\
const response = await fetch(\"/api/a\");
const request = new XMLHttpRequest();
localStorage.setItem(\"a\", \"b\");
const text = window.sessionStorage.getItem(\"a\");
const send = globalThis.fetch;
self.fetch(\"/a\");
";

#[test]
fn a_request_and_a_storage_read_fail() {
    assert_eq!(
        problems("src/page/login/context.ts", SOURCE),
        [
            (1, "The file uses `fetch` of the browser directly.".to_owned()),
            (2, "The file uses `XMLHttpRequest` of the browser directly.".to_owned()),
            (3, "The file uses `localStorage` of the browser directly.".to_owned()),
            (4, "The file uses `sessionStorage` of the browser directly.".to_owned()),
            (5, "The file uses `fetch` of the browser directly.".to_owned()),
            (6, "The file uses `fetch` of the browser directly.".to_owned()),
        ]
    );
}

#[test]
fn a_test_file_is_not_checked() {
    assert!(problems("tests/util/a.test.ts", SOURCE).is_empty());
}

#[test]
fn a_name_that_the_file_declares_and_a_property_of_a_different_object_pass() {
    let source = "\
import {fetch} from \"util/request\";
function load(localStorage: Map<string, string>): void {
    fetch(localStorage.get(\"a\"));
    client.fetch();
    client.window.fetch();
    const self = client;
    self.fetch();
    const type: XMLHttpRequest | null = null;
    const key = \"fetch\";
}
";
    assert!(problems("src/page/login/context.ts", source).is_empty());
}

#[test]
fn the_error_has_the_position_of_the_name_and_the_fix_of_the_name() {
    let path = Path::new("src/page/login/context.ts");
    let found = diagnose(path, &TsFile::parse(path, SOURCE).unwrap());
    let columns: Vec<_> = found.iter().map(|item| item.column).collect();
    assert_eq!(columns, [24, 21, 1, 14, 14, 1]);
    assert_eq!(
        found[0].fix.as_deref(),
        Some("Send a request to the API with `ajax` or `upload` in a function in `util/ajax/api`. Download a file with `downloadFile` of `ian-framework-fe`.")
    );
    assert_eq!(found[2].fix.as_deref(), Some("Use `createStorage` of `ian-framework-fe`."));
    assert!(problems("vite.config.ts", SOURCE).is_empty());
}
