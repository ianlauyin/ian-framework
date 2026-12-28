use std::slice;

use ian_lint::rule::project_structure::error_message_sync::diagnose;

use crate::support::check_sides;
use crate::support::tree_of;

const CONSTANTS: &str = "pub(crate) const NOT_FOUND: &str = \"not_found\";\npub(crate) const LOGIN_FAILED: &str = \"login_failed\";\nconst LIMIT: u32 = 3;\n";

fn problems(files: &[(&str, &str)]) -> Vec<(String, u32, String)> {
    let found = check_sides(diagnose, &tree_of(files));
    found.into_iter().map(|item| (item.path.display().to_string(), item.line, item.problem)).collect()
}

#[test]
fn two_lists_with_the_same_messages_pass() {
    let messages = "export enum ErrorMessage {\n    LoginFailed = \"login_failed\",\n    NotFound = \"not_found\",\n}\nexport enum Other { A = \"a\" }\n";
    assert!(problems(&[("backend/src/error_message.rs", CONSTANTS), ("src/util/ajax/error-message.ts", messages)]).is_empty());
}

#[test]
fn each_absent_file_is_an_error() {
    let messages = "export enum ErrorMessage { A = \"a\" }\n";
    let path = "src/util/ajax/error-message.ts".to_owned();
    let no_frontend_file = (path.clone(), 1, "The frontend has no file `src/util/ajax/error-message.ts`.".to_owned());
    let no_backend_file = (path, 1, "The backend has no file `src/error_message.rs`.".to_owned());
    assert_eq!(problems(&[("backend/src/error_message.rs", CONSTANTS)]), slice::from_ref(&no_frontend_file));
    assert_eq!(problems(&[("src/util/ajax/error-message.ts", messages)]), slice::from_ref(&no_backend_file));
    assert_eq!(problems(&[]), [no_frontend_file, no_backend_file]);
}

#[test]
fn a_file_with_no_enum_does_not_have_each_message() {
    let found = problems(&[("backend/src/error_message.rs", CONSTANTS), ("src/util/ajax/error-message.ts", "\nexport enum Other { A = \"a\" }\n")]);
    let messages = ["not_found", "login_failed"].map(|message| {
        (
            "src/util/ajax/error-message.ts".to_owned(),
            1,
            format!("The enum `ErrorMessage` does not have the message `{message}` of the backend file `src/error_message.rs`."),
        )
    });
    assert_eq!(found, messages);
}

#[test]
fn each_error_is_in_the_frontend() {
    let messages = "export enum ErrorMessage {\n    NotFound = \"not_found\",\n    Gone = \"gone\",\n}\n";
    assert_eq!(
        problems(&[("backend/src/error_message.rs", CONSTANTS), ("src/util/ajax/error-message.ts", messages)]),
        [
            (
                "src/util/ajax/error-message.ts".to_owned(),
                1,
                "The enum `ErrorMessage` does not have the message `login_failed` of the backend file `src/error_message.rs`.".to_owned()
            ),
            (
                "src/util/ajax/error-message.ts".to_owned(),
                3,
                "The message `gone` is not a constant in the backend file `src/error_message.rs`.".to_owned()
            ),
        ]
    );
}
