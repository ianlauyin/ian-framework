use std::path::Path;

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

const ENUM: &str = "ErrorMessage";

pub fn diagnose(_root: &Path, frontend: &FileTree, backend: &FileTree) -> Vec<Diagnostic> {
    let constants_path = Path::new("src/error_message.rs");
    let enum_path = Path::new("src/util/ajax/error-message.ts");
    // A project with only one of the two files does not have this structure.
    let (Some(File::Rs { rs, .. }), Some(File::Ts { ts })) = (backend.get(constants_path), frontend.get(enum_path)) else {
        return Vec::new();
    };
    let Some(messages) = ts.semantic.nodes().iter().find_map(|node| {
        let AstKind::TSEnumDeclaration(declaration) = node.kind() else { return None };
        (declaration.id.name == ENUM).then_some(declaration)
    }) else {
        return Vec::new();
    };
    let members = &messages.body.members;
    let constants: Vec<String> = rs.items().iter().filter_map(constant_value).collect();

    let mut diagnostics = Vec::new();
    let (enum_line, enum_column) = ts.position(messages.span.start);
    for constant in &constants {
        if !members.iter().any(|member| member_value(ts, member) == Some(constant.as_str())) {
            diagnostics.push(Diagnostic::ian_lint(
                enum_path,
                enum_line,
                enum_column,
                RULE,
                format!("The enum `{ENUM}` does not have the message `{constant}` of `backend/{}`.", constants_path.display()),
                "Add the message to the enum.",
            ));
        }
    }
    for member in members {
        let Some(value) = member_value(ts, member) else { continue };
        if !constants.iter().any(|constant| constant == value) {
            let (line, column) = ts.position(member.span.start);
            diagnostics.push(Diagnostic::ian_lint(
                enum_path,
                line,
                column,
                RULE,
                format!("The message `{value}` is not a constant in `backend/{}`.", constants_path.display()),
                "Remove the message from the enum, or add the constant to the backend.",
            ));
        }
    }
    filter_diagnostics(diagnostics, ts.semantic.source_text())
}

/// The value of `Name = "value"`. `None` for a member with a different value or with no value.
fn member_value(file: &TsFile, member: &TSEnumMember<'static>) -> Option<&'static str> {
    let Some(Expression::StringLiteral(value)) = &member.initializer else { return None };
    Some(file.string(value))
}

/// The value of a top-level constant with a string literal.
fn constant_value(item: &Item) -> Option<String> {
    let Item::Const(constant) = item else { return None };
    let Expr::Lit(ExprLit { lit: Lit::Str(value), .. }) = &*constant.expr else { return None };
    Some(value.value())
}

#[cfg(test)]
mod tests {
    use super::diagnose;

    use crate::project_structure::tests::check;
    use crate::tests::tree_of;

    const CONSTANTS: &str = "pub(crate) const NOT_FOUND: &str = \"not_found\";\npub(crate) const LOGIN_FAILED: &str = \"login_failed\";\nconst LIMIT: u32 = 3;\n";

    fn problems(files: &[(&str, &str)]) -> Vec<(String, u32, String)> {
        let found = check(diagnose, &tree_of(files));
        found.into_iter().map(|item| (item.path.display().to_string(), item.line, item.problem)).collect()
    }

    #[test]
    fn two_lists_with_the_same_messages_pass() {
        let messages = "export enum ErrorMessage {\n    LoginFailed = \"login_failed\",\n    NotFound = \"not_found\",\n}\nexport enum Other { A = \"a\" }\n";
        assert!(problems(&[("backend/src/error_message.rs", CONSTANTS), ("src/util/ajax/error-message.ts", messages)]).is_empty());
    }

    #[test]
    fn a_project_with_one_file_is_not_checked() {
        assert!(problems(&[("backend/src/error_message.rs", CONSTANTS), ("src/util/ajax/error-message.ts", "export enum Other { A = \"a\" }\n")]).is_empty());
        assert!(problems(&[("backend/src/lib.rs", CONSTANTS), ("src/util/ajax/error-message.ts", "export enum ErrorMessage { A = \"a\" }\n")]).is_empty());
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
                    "The enum `ErrorMessage` does not have the message `login_failed` of `backend/src/error_message.rs`.".to_owned()
                ),
                (
                    "src/util/ajax/error-message.ts".to_owned(),
                    3,
                    "The message `gone` is not a constant in `backend/src/error_message.rs`.".to_owned()
                ),
            ]
        );
    }

    #[test]
    fn an_ignore_comment_in_the_frontend_stops_the_rule() {
        let messages = "// ian-lint-ignore --rule error-message-sync: the frontend does not show each message\nexport enum ErrorMessage {\n    NotFound = \"not_found\",\n    Gone = \"gone\", // ian-lint-ignore --rule error-message-sync: an old server sends it\n    Count = 1,\n}\n";
        assert!(problems(&[("backend/src/error_message.rs", CONSTANTS), ("src/util/ajax/error-message.ts", messages)]).is_empty());
    }
}
