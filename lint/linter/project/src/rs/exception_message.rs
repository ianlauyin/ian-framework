use std::path::Path;

use syn::parse::Parser as _;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned as _;
use syn::visit::Visit;
use syn::{Block, Expr, Macro, Stmt, Token, visit};

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "exception-message",
    reason: Some("The client reads the message of an API error, so each message is a constant in one file."),
};

const MODULE: &str = "error_message";

pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src/router/api") && path != Path::new("src/router/api.rs") {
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
        let args: Vec<Stmt> = if let Ok(exprs) = Punctuated::<Expr, Token![,]>::parse_terminated.parse2(mac.tokens.clone()) {
            exprs.into_iter().map(|expr| Stmt::Expr(expr, None)).collect()
        } else {
            Block::parse_within.parse2(mac.tokens.clone()).unwrap_or_default()
        };
        if mac.path.segments.last().is_some_and(|segment| segment.ident == "exception") {
            // `severity = ...`, `code = ...` and `source = ...` are assignments. The other argument is the message.
            let exprs = args.iter().filter_map(|stmt| if let Stmt::Expr(expr, _) = stmt { Some(expr) } else { None });
            let message = exprs.into_iter().find(|expr| !matches!(expr, Expr::Assign(_)));
            if let Some(message) = message.filter(|message| !is_constant(message)) {
                let start = message.span().start();
                self.diagnostics.push(Diagnostic::ian_lint(
                    self.path,
                    start.line as u32,
                    start.column as u32 + 1,
                    RULE,
                    format!("The message of `exception!` is not a constant of `{MODULE}`."),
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
    use crate::rs::tests::with_source;

    const SOURCE: &str = "\
fn run() -> Exception {
    let other = || exception!(code = error_code::NOT_FOUND, \"not found\");
    exception!(severity = Severity::Warn, code = error_code::NOT_FOUND, format!(\"no {id}\"), source = err);
    exception!(code = CODE, MESSAGE)
}
";

    #[test]
    fn a_constant_of_error_message_passes() {
        let source = "\
fn run() -> Exception {
    let other = || exception!(code = error_code::NOT_FOUND, crate::error_message::NOT_FOUND);
    exception!(severity = Severity::Warn, code = error_code::NOT_FOUND, error_message::CLIENT_NOT_FOUND, source = err)
}
";
        assert!(with_source(Path::new("src/router/api/client.rs"), source, diagnose).is_empty());
    }

    #[test]
    fn a_different_message_in_the_api_router_fails() {
        for path in ["src/router/api/client.rs", "src/router/api.rs", "src/router/api/team/member.rs"] {
            let found = with_source(Path::new(path), SOURCE, diagnose);
            let places: Vec<_> = found.iter().map(|item| (item.line, item.column)).collect();
            assert_eq!(places, [(2, 61), (3, 73), (4, 29)], "{path}");
            assert_eq!(found[0].rule.id, "exception-message");
            assert_eq!(found[0].problem, "The message of `exception!` is not a constant of `error_message`.");
        }
    }

    #[test]
    fn a_file_outside_the_api_router_is_not_checked() {
        for path in ["src/ops/router/account.rs", "src/router.rs", "src/util/mailer.rs", "tests/router/api/client.rs"] {
            assert!(with_source(Path::new(path), SOURCE, diagnose).is_empty(), "{path}");
        }
    }
}
