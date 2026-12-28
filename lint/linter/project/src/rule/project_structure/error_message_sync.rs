use std::path::Path;

use oxc_ast::ast::Declaration;
use syn::Expr;
use syn::ExprLit;
use syn::Item;
use syn::Lit;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::File;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

use crate::file::rs::RsFileExt as _;
use crate::file::ts::TsFileExt as _;

pub const RULE: Rule = Rule {
    id: "error-message-sync",
    reason: Some("The frontend finds the text of an API error by its message. A message that is not in the enum has no text, and a message that is not in the backend is never used."),
};

pub fn diagnose(frontend: &FileTree, backend: &FileTree) -> Vec<Diagnostic> {
    let path = Path::new("src/util/ajax/error-message.ts");
    let frontend_file = frontend.get(path);
    let backend_file = backend.get(Path::new("src/error_message.rs"));

    let mut diagnostics = Vec::new();
    if frontend_file.is_none() {
        let problem = "The frontend has no file `src/util/ajax/error-message.ts`.";
        let fix = "Add the file with the enum `ErrorMessage`.";
        diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
    }
    if backend_file.is_none() {
        let problem = "The backend has no file `src/error_message.rs`.";
        let fix = "Add the file with a string constant for each message.";
        diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
    }
    let (Some(ts), Some(rs)) = (frontend_file.and_then(File::ts), backend_file.and_then(File::rs)) else {
        return diagnostics;
    };

    let constants: Vec<String> = rs.items().iter().filter_map(constant_value).collect();
    let error_message = ts.declarations().find_map(|(_, declaration)| {
        let Declaration::TSEnumDeclaration(declaration) = declaration else { return None };
        (declaration.id.name == "ErrorMessage").then_some(declaration)
    });
    // Without the enum, each constant is an absent message at the start of the file.
    let (enum_line, enum_column) = error_message.map_or((1, 1), |declaration| ts.position(declaration.span.start));
    let members = error_message.map_or(&[][..], |declaration| &declaration.body.members[..]);

    for constant in &constants {
        if members.iter().any(|member| ts.enum_value(member) == Some(constant.as_str())) {
            continue;
        }
        let problem = format!("The enum `ErrorMessage` does not have the message `{constant}` of the backend file `src/error_message.rs`.");
        let fix = "Add the message to the enum.";
        diagnostics.push(Diagnostic::ian_lint(path, enum_line, enum_column, RULE, problem, fix));
    }
    for member in members {
        let Some(message) = ts.enum_value(member) else { continue };
        if constants.iter().any(|constant| constant == message) {
            continue;
        }
        let (line, column) = ts.position(member.span.start);
        let problem = format!("The message `{message}` is not a constant in the backend file `src/error_message.rs`.");
        let fix = "Remove the message from the enum.";
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}

/// `value` of `const NAME: &str = "value";`.
fn constant_value(item: &Item) -> Option<String> {
    let Item::Const(constant) = item else { return None };
    let Expr::Lit(ExprLit { lit: Lit::Str(value), .. }) = &*constant.expr else { return None };
    Some(value.value())
}

#[cfg(test)]
mod tests {
    use super::constant_value;

    #[test]
    fn constant_value_is_only_of_a_string_constant() {
        let values = ["const A: &str = \"a\";", "const A: u8 = 1;", "static A: &str = \"a\";"].map(|source| constant_value(&syn::parse_str(source).unwrap()));
        assert_eq!(values, [Some("a".to_owned()), None, None]);
    }
}
