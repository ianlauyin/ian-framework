use std::collections::HashSet;
use std::ptr;

use syn::Expr;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::exception_call::ExceptionCall;
use ian_lint_core::file::rs::node::Node;
use ian_lint_core::file::rs::position::SpannedExt as _;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

use crate::file::path::BePathExt as _;
use crate::file::rs::NodeExt as _;
use crate::file::rs::crate_function::CrateFunction;
use crate::file::rs::crate_function::FunctionsByName;

pub const RULE: Rule = Rule {
    id: "exception-message",
    reason: Some("The client can read these messages, so they are all in one file."),
};

/// Starts at each function of a router and follows the calls to the functions that return `Exception`.
pub fn diagnose(files: &FileTree) -> Vec<Diagnostic> {
    let functions = CrateFunction::all(files);
    let mut by_name = FunctionsByName::new();
    for function in functions.iter().filter(|function| function.returns("Exception")) {
        by_name.entry(&function.sig.ident).or_default().push(function);
    }

    let mut waiting: Vec<_> = functions.iter().filter(|function| function.path.is_router()).collect();
    let mut checked = HashSet::new();
    let mut diagnostics = Vec::new();
    while let Some(function) = waiting.pop() {
        if !checked.insert(ptr::from_ref(function)) {
            continue;
        }
        for node in &Node::of_block(function.body) {
            waiting.extend(function.called_functions(node, &by_name));

            let Some(call) = ExceptionCall::of_node(node) else { continue };
            let Some(message) = call.message else { continue };
            // The framework does not send the message of `INTERNAL_ERROR` to the client.
            let is_internal_error = matches!(call.code, Some(Expr::Path(code)) if code.path.segments.last().is_some_and(|name| name.ident == "INTERNAL_ERROR"));
            // A path that ends with `error_message::NAME`.
            let is_error_message = matches!(message, Expr::Path(message) if message.path.segments.iter().rev().nth(1).is_some_and(|module| module.ident == "error_message"));
            if is_internal_error || is_error_message {
                continue;
            }
            let (line, column) = message.position();
            diagnostics.push(Diagnostic::ian_lint(
                function.path,
                line,
                column,
                RULE,
                "The message of `exception!` is not from `error_message.rs`.",
                "Use a constant from `error_message.rs`. To hide the message from the client, use the code `INTERNAL_ERROR`.",
            ));
        }
    }
    diagnostics.sort_by(|a, b| (&a.path, a.line, a.column).cmp(&(&b.path, b.line, b.column)));
    diagnostics
}
