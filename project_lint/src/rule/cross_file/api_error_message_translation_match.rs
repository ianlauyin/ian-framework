// The message `{value}` is not a value of the enum `ErrorMessage` in `{path}`.
// Add the message to the enum.
// The message `{value}` is not a constant in `{path}`.
// Add the constant, or remove the message from the enum.
// Why a lint rule: The frontend finds the text of an API error by its message, so the two lists of messages must be the same.

use std::path::{Path, PathBuf};

use syn::{Expr, ExprLit, Item, Lit};

use crate::diagnostic::Diagnostic;
use crate::file::ParsedSourceFile;
use crate::file::place::strip_current_dir_components;
use crate::file::rs::position;
use crate::file::ts::kind::TsNodeKind;
use crate::file_tree::SourceFileIndex;
use crate::rule::Rule;
use crate::rule::check::apply_inline_suppressions;

pub const RULE: Rule = Rule {
    id: "api-error-message-translation-match",
    reason: Some("The frontend finds the text of an API error by its message, so the two lists of messages must be the same."),
};

const CONSTANTS: &str = "error_message.rs";
const ENUM_FILE: &str = "util/ajax/error-message.ts";
const ENUM: &str = "ErrorMessage";

pub fn diagnose(files: &SourceFileIndex, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let constants = srcs.iter().find_map(|src| {
        let path = strip_current_dir_components(src).join(CONSTANTS);
        let ParsedSourceFile::Rs { source, rs } = files.get(&path)? else {
            return None;
        };
        Some((path, source, rs))
    });
    let messages = srcs.iter().find_map(|src| {
        let path = strip_current_dir_components(src).join(ENUM_FILE);
        let ParsedSourceFile::Ts { source, ts } = files.get(&path)? else {
            return None;
        };
        let members = ts.nodes.iter().find_map(|node| {
            if let TsNodeKind::Enum { name, members } = &node.kind {
                (name == ENUM).then_some(members)
            } else {
                None
            }
        })?;
        Some((path, source, members))
    });
    // A project with only one of the two files does not have this structure.
    let (Some((constants_path, constants_source, constants)), Some((enum_path, enum_source, members))) = (constants, messages) else {
        return Vec::new();
    };
    let values: Vec<(String, u32, u32)> = constants.ast.items.iter().filter_map(constant_value).collect();

    let mut diagnostics = Vec::new();
    for (value, line, column) in &values {
        if !members.iter().any(|member| member.value.as_ref() == Some(value)) {
            diagnostics.push(Diagnostic::ian_project_lint(
                &constants_path,
                *line,
                *column,
                RULE,
                format!("The message `{value}` is not a value of the enum `{ENUM}` in `{}`.", enum_path.display()),
                "Add the message to the enum.",
            ));
        }
    }
    apply_inline_suppressions(&mut diagnostics, constants_source);
    let mut found = Vec::new();
    for member in members {
        let Some(value) = &member.value else {
            continue;
        };
        if !values.iter().any(|(constant, _, _)| constant == value) {
            found.push(Diagnostic::ian_project_lint(
                Path::new(&enum_path),
                member.line,
                member.column,
                RULE,
                format!("The message `{value}` is not a constant in `{}`.", constants_path.display()),
                "Add the constant, or remove the message from the enum.",
            ));
        }
    }
    apply_inline_suppressions(&mut found, enum_source);
    diagnostics.extend(found);
    diagnostics
}

/// The value and the place of a top-level constant with a string literal.
fn constant_value(item: &Item) -> Option<(String, u32, u32)> {
    let Item::Const(constant) = item else {
        return None;
    };
    let Expr::Lit(ExprLit { lit: Lit::Str(value), .. }) = &*constant.expr else {
        return None;
    };
    let (line, column) = position(constant.ident.span());
    Some((value.value(), line, column))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::cross_file::tests::tree_of;

    const CONSTANTS: &str = "pub(crate) const NOT_FOUND: &str = \"not_found\";\npub(crate) const LOGIN_FAILED: &str = \"login_failed\";\nconst LIMIT: u32 = 3;\n";

    fn problems(files: &[(&str, &str)]) -> Vec<(String, u32, String)> {
        let found = diagnose(&tree_of(files), &[PathBuf::from("web/src"), PathBuf::from("api/src")]);
        found.into_iter().map(|item| (item.path.display().to_string(), item.line, item.problem)).collect()
    }

    #[test]
    fn two_lists_with_the_same_messages_pass() {
        let messages = "export enum ErrorMessage {\n    LoginFailed = \"login_failed\",\n    NotFound = \"not_found\",\n}\nexport enum Other { A = \"a\" }\n";
        assert!(problems(&[("api/src/error_message.rs", CONSTANTS), ("web/src/util/ajax/error-message.ts", messages)]).is_empty());
    }

    #[test]
    fn a_project_with_one_file_is_not_checked() {
        assert!(problems(&[("api/src/error_message.rs", CONSTANTS), ("web/src/util/ajax/error-message.ts", "export enum Other { A = \"a\" }\n")]).is_empty());
        assert!(problems(&[("api/src/lib.rs", CONSTANTS), ("web/src/util/ajax/error-message.ts", "export enum ErrorMessage { A = \"a\" }\n")]).is_empty());
    }

    #[test]
    fn a_message_on_one_side_only_fails() {
        let messages = "export enum ErrorMessage {\n    NotFound = \"not_found\",\n    Gone = \"gone\",\n}\n";
        assert_eq!(
            problems(&[("api/src/error_message.rs", CONSTANTS), ("web/src/util/ajax/error-message.ts", messages)]),
            [
                (
                    "api/src/error_message.rs".to_owned(),
                    2,
                    "The message `login_failed` is not a value of the enum `ErrorMessage` in `web/src/util/ajax/error-message.ts`.".to_owned()
                ),
                (
                    "web/src/util/ajax/error-message.ts".to_owned(),
                    3,
                    "The message `gone` is not a constant in `api/src/error_message.rs`.".to_owned()
                ),
            ]
        );
    }
}
