// The message of `app_error!` is not a constant of `error_message`.
// Add a constant to `error_message.rs` and pass it as `error_message::NAME`.
// Why a lint rule: The client reads the message of an API error, so each message is a constant in one file.

use std::path::{Path, PathBuf};

use syn::spanned::Spanned as _;
use syn::visit::Visit;
use syn::{Expr, Macro, Stmt, visit};

use crate::diagnostic::Diagnostic;
use crate::file::place::PackageRelativePath;
use crate::file::rs::macro_body::parse_macro_statements;
use crate::file::rs::{ParsedRustFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "api-error-message-constant",
    reason: Some("The client reads the message of an API error, so each message is a constant in one file."),
};

const MODULE: &str = "error_message";

pub fn diagnose(path: &Path, file: &ParsedRustFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = PackageRelativePath::new(path, srcs);
    if !matches!(place.parts()[..], ["router", "api" | "api.rs", ..]) {
        return Vec::new();
    }
    let mut pass = Pass { path, diagnostics: Vec::new() };
    pass.visit_file(&file.ast);
    pass.diagnostics
}

struct Pass<'a> {
    path: &'a Path,
    diagnostics: Vec<Diagnostic>,
}

impl Visit<'_> for Pass<'_> {
    fn visit_macro(&mut self, mac: &Macro) {
        let args = parse_macro_statements(mac);
        if mac.path.segments.last().is_some_and(|segment| segment.ident == "app_error") {
            // `severity = ...`, `code = ...` and `source = ...` are assignments. The other argument is the message.
            let exprs = args.iter().filter_map(|stmt| if let Stmt::Expr(expr, _) = stmt { Some(expr) } else { None });
            let message = exprs.into_iter().find(|expr| !matches!(expr, Expr::Assign(_)));
            if let Some(message) = message.filter(|message| !is_constant(message)) {
                let (line, column) = position(message.span());
                self.diagnostics.push(Diagnostic::ian_project_lint(
                    self.path,
                    line,
                    column,
                    RULE,
                    format!("The message of `app_error!` is not a constant of `{MODULE}`."),
                    format!("Add a constant to `{MODULE}.rs` and pass it as `{MODULE}::NAME`."),
                ));
            }
        }
        visit::visit_macro(self, mac);
        for stmt in &args {
            self.visit_stmt(stmt);
        }
    }
}

fn is_constant(message: &Expr) -> bool {
    let Expr::Path(path) = message else {
        return false;
    };
    let mut segments = path.path.segments.iter().rev();
    segments.next().is_some() && segments.next().is_some_and(|module| module.ident == MODULE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::rs::tests::with_source;

    const SOURCE: &str = "\
fn run() -> AppError {
    let other = || app_error!(code = error_response::NOT_FOUND, \"not found\");
    app_error!(severity = Severity::Warn, code = error_response::NOT_FOUND, format!(\"no {id}\"), source = err);
    app_error!(code = CODE, MESSAGE)
}
";

    #[test]
    fn a_constant_of_error_message_passes() {
        let source = "\
fn run() -> AppError {
    let other = || app_error!(code = error_response::NOT_FOUND, crate::error_message::NOT_FOUND);
    app_error!(severity = Severity::Warn, code = error_response::NOT_FOUND, error_message::CLIENT_NOT_FOUND, source = err)
}
";
        let srcs = [PathBuf::from("api/src")];
        assert!(with_source(Path::new("api/src/router/api/client.rs"), source, &srcs, diagnose).is_empty());
    }

    #[test]
    fn a_different_message_in_the_api_router_fails() {
        let srcs = [PathBuf::from("api/src")];
        for path in ["api/src/router/api/client.rs", "api/src/router/api.rs", "api/src/router/api/team/member.rs"] {
            let found = with_source(Path::new(path), SOURCE, &srcs, diagnose);
            let places: Vec<_> = found.iter().map(|item| (item.line, item.column)).collect();
            assert_eq!(places, [(2, 65), (3, 77), (4, 29)], "{path}");
            assert_eq!(found[0].rule.id, "api-error-message-constant");
            assert_eq!(found[0].problem, "The message of `app_error!` is not a constant of `error_message`.");
        }
    }

    #[test]
    fn a_file_outside_the_api_router_is_not_checked() {
        let srcs = [PathBuf::from("api/src")];
        for path in ["api/src/ops/router/account.rs", "api/src/router.rs", "api/src/util/mailer.rs", "api/tests/router/api/client.rs"] {
            assert!(with_source(Path::new(path), SOURCE, &srcs, diagnose).is_empty(), "{path}");
        }
    }
}
