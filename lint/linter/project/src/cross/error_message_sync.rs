use std::path::PathBuf;

use oxc_ast::AstKind;
use oxc_ast::ast::Expression;
use oxc_ast::ast::TSEnumMember;
use syn::Expr;
use syn::ExprLit;
use syn::Item;
use syn::Lit;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::File;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::lint_ignore::filter_diagnostics;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "error-message-sync",
    reason: Some("The frontend finds the text of an API error by its message, so the two lists of messages must be the same."),
};

const CONSTANTS: &str = "error_message.rs";
const ENUM_FILE: &str = "util/ajax/error-message.ts";
const ENUM: &str = "ErrorMessage";

pub fn diagnose(files: &FileTree, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let constants = srcs.iter().find_map(|src| {
        let path = src.join(CONSTANTS);
        let File::Rs { source, rs } = files.get(&path)? else { return None };
        Some((path, source, rs))
    });
    let messages = srcs.iter().find_map(|src| {
        let path = src.join(ENUM_FILE);
        let File::Ts { ts } = files.get(&path)? else { return None };
        let members = ts.semantic.nodes().iter().find_map(|node| {
            let AstKind::TSEnumDeclaration(declaration) = node.kind() else { return None };
            (declaration.id.name == ENUM).then_some(&declaration.body.members)
        })?;
        Some((path, ts, members))
    });
    // A project with only one of the two files does not have this structure.
    let (Some((constants_path, constants_source, constants)), Some((enum_path, ts, members))) = (constants, messages) else {
        return Vec::new();
    };
    let values: Vec<(String, u32, u32)> = constants.items().iter().filter_map(constant_value).collect();

    let mut constant_diagnostics = Vec::new();
    for (value, line, column) in &values {
        if !members.iter().any(|member| member_value(ts, member) == Some(value.as_str())) {
            constant_diagnostics.push(Diagnostic::ian_lint(
                &constants_path,
                *line,
                *column,
                RULE,
                format!("The message `{value}` is not a value of the enum `{ENUM}` in `{}`.", enum_path.display()),
                "Add the message to the enum.",
            ));
        }
    }
    let mut diagnostics = filter_diagnostics(constant_diagnostics, constants_source);
    let mut enum_diagnostics = Vec::new();
    for member in members {
        let Some(value) = member_value(ts, member) else { continue };
        if !values.iter().any(|(constant, _, _)| constant == value) {
            let (line, column) = ts.position(member.span.start);
            enum_diagnostics.push(Diagnostic::ian_lint(
                &enum_path,
                line,
                column,
                RULE,
                format!("The message `{value}` is not a constant in `{}`.", constants_path.display()),
                "Add the constant, or remove the message from the enum.",
            ));
        }
    }
    diagnostics.extend(filter_diagnostics(enum_diagnostics, ts.semantic.source_text()));
    diagnostics
}

/// The value of `Name = "value"`. `None` for a member with a different value or with no value.
fn member_value(file: &TsFile, member: &TSEnumMember<'static>) -> Option<&'static str> {
    let Some(Expression::StringLiteral(value)) = &member.initializer else { return None };
    Some(file.string(value))
}

/// The value and the place of a top-level constant with a string literal.
fn constant_value(item: &Item) -> Option<(String, u32, u32)> {
    let Item::Const(constant) = item else { return None };
    let Expr::Lit(ExprLit { lit: Lit::Str(value), .. }) = &*constant.expr else { return None };
    let start = constant.ident.span().start();
    Some((value.value(), start.line as u32, start.column as u32 + 1))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::diagnose;

    use crate::tests::tree_of;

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

    #[test]
    fn an_ignore_comment_stops_the_rule_on_each_side() {
        let constants = "const NOT_FOUND: &str = \"not_found\";\n// ian-lint-ignore --rule error-message-sync: the frontend does not show it\nconst LOGIN_FAILED: &str = \"login_failed\";\n";
        let messages = "export enum ErrorMessage {\n    NotFound = \"not_found\",\n    Gone = \"gone\", // ian-lint-ignore --rule error-message-sync: an old server sends it\n    Count = 1,\n}\n";
        let files = [("src/error_message.rs", constants), ("../frontend/src/util/ajax/error-message.ts", messages)];
        assert!(diagnose(&tree_of(&files), &[PathBuf::from("src"), PathBuf::from("../frontend/src")]).is_empty());
    }
}
