use std::collections::BTreeMap;
use std::path::PathBuf;

use oxc_ast::AstKind;
use oxc_ast::ast::{Argument, Expression};
use syn::parse::Parser as _;
use syn::punctuated::Punctuated;
use syn::visit::Visit;
use syn::{Block, Expr, ExprCall, ExprLit, ExprMethodCall, Ident, Lit, Macro, Token, visit};

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::lint_ignore::filter_diagnostics;
use ian_lint_core::lint::rule::Rule;

use crate::cross::ajax_pair::ajax_pairs;

pub const RULE: Rule = Rule {
    id: "ajax-path",
    reason: Some("A call with a path or a method that the handler file does not have fails only at run time."),
};

const AJAX: &str = "ajax";
const UPLOAD: &str = "upload";
/// `upload` does not add this to its path.
const UPLOAD_PREFIX: &str = "/api";
const METHODS: &[&str] = &["get", "post", "put", "delete", "patch"];

pub fn diagnose(files: &FileTree, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for pair in ajax_pairs(files, srcs) {
        let routes = routes(pair.rs);
        let handler_file = pair.rs_path.display();
        let mut found = Vec::new();
        for node in pair.ts.semantic.nodes().iter() {
            let AstKind::CallExpression(call) = node.kind() else { continue };
            let Expression::Identifier(callee) = &call.callee else { continue };
            let function = callee.name.as_str();
            if function != AJAX && function != UPLOAD {
                continue;
            }
            let (line, column) = pair.ts.position(call.span.start);
            let mut arguments = call.arguments.iter();
            let Some(Argument::StringLiteral(text)) = arguments.next() else {
                found.push(Diagnostic::ian_lint(
                    pair.ts_path,
                    line,
                    column,
                    RULE,
                    format!("The path of `{function}` is not a string literal."),
                    "Write the path of the route as a string literal.",
                ));
                continue;
            };
            let text = pair.ts.string(text);
            let (path, method) = if function == UPLOAD {
                (text.strip_prefix(UPLOAD_PREFIX).unwrap_or(text), Some("post".to_owned()))
            } else if let Some(Argument::StringLiteral(method)) = arguments.next() {
                (text, Some(pair.ts.string(method).to_ascii_lowercase()))
            } else {
                (text, None)
            };
            let Some(methods) = routes.get(path) else {
                found.push(Diagnostic::ian_lint(
                    pair.ts_path,
                    line,
                    column,
                    RULE,
                    format!("The path `{path}` is not a route in `{handler_file}`."),
                    "Use the path of a route of the handler file.",
                ));
                continue;
            };
            if let Some(method) = method.filter(|method| !methods.contains(method)) {
                found.push(Diagnostic::ian_lint(
                    pair.ts_path,
                    line,
                    column,
                    RULE,
                    format!("The route `{path}` in `{handler_file}` has no `{}` handler.", method.to_ascii_uppercase()),
                    "Use the method of the route.",
                ));
            }
        }
        diagnostics.extend(filter_diagnostics(found, pair.ts.semantic.source_text()));
    }
    diagnostics
}

/// The methods of each path in `.route("/path", get(a).post(b))`.
fn routes(file: &RsFile) -> BTreeMap<String, Vec<String>> {
    let mut pass = Routes { routes: BTreeMap::new() };
    pass.visit_file(&file.ast);
    pass.routes
}

struct Routes {
    routes: BTreeMap<String, Vec<String>>,
}

impl Visit<'_> for Routes {
    fn visit_expr_method_call(&mut self, call: &ExprMethodCall) {
        let mut args = call.args.iter();
        if call.method == "route"
            && let Some(Expr::Lit(ExprLit { lit: Lit::Str(path), .. })) = args.next()
            && let Some(handlers) = args.next()
        {
            let mut methods = Methods { methods: Vec::new() };
            methods.visit_expr(handlers);
            self.routes.entry(path.value()).or_default().extend(methods.methods);
        }
        visit::visit_expr_method_call(self, call);
    }

    fn visit_macro(&mut self, mac: &Macro) {
        if let Ok(exprs) = Punctuated::<Expr, Token![,]>::parse_terminated.parse2(mac.tokens.clone()) {
            for expr in &exprs {
                self.visit_expr(expr);
            }
        } else if let Ok(stmts) = Block::parse_within.parse2(mac.tokens.clone()) {
            for stmt in &stmts {
                self.visit_stmt(stmt);
            }
        }
    }
}

struct Methods {
    methods: Vec<String>,
}

impl Visit<'_> for Methods {
    fn visit_expr_call(&mut self, call: &ExprCall) {
        if let Expr::Path(path) = &*call.func
            && let Some(last) = path.path.segments.last()
        {
            self.add(&last.ident);
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_expr_method_call(&mut self, call: &ExprMethodCall) {
        self.add(&call.method);
        visit::visit_expr_method_call(self, call);
    }
}

impl Methods {
    fn add(&mut self, ident: &Ident) {
        let name = ident.to_string();
        if METHODS.contains(&name.as_str()) {
            self.methods.push(name);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::diagnose;
    use crate::folder::tests::tree_of;

    const HANDLERS: &str = "\
fn client() -> Router {
    Router::new()
        .route(\"/clients\", get(list).post(create))
        .route(\"/clients/{id}\", routing::put(update))
        .route(\"/clients/{id}/logo\", post(logo))
}
";

    fn problems(service: &str) -> Vec<(u32, String)> {
        let files = [("web/src/util/ajax/api/client.ts", service), ("api/src/router/api/client.rs", HANDLERS)];
        let found = diagnose(&tree_of(&files), &[PathBuf::from("web/src"), PathBuf::from("api/src")]);
        found.into_iter().map(|item| (item.line, item.problem)).collect()
    }

    #[test]
    fn a_call_with_a_route_of_the_handler_file_passes() {
        let service = "\
export function clientListAjax() {
    return ajax(\"/clients\", \"GET\");
}
export function clientCreateAjax(request) {
    return ajax(\"/clients\", \"POST\", request);
}
export function clientUpdateAjax(id, request) {
    return ajax(\"/clients/{id}\", \"PUT\", request, {id});
}
export function clientLogoAjax(file) {
    other(\"/no-route\");
    return upload(\"/api/clients/{id}/logo\", \"file\", file);
}
";
        assert!(problems(service).is_empty());
    }

    #[test]
    fn a_call_with_a_different_path_or_method_fails() {
        let service = "\
export function clientListAjax(path) {
    ajax(\"/client\", \"GET\");
    ajax(\"/clients\", \"DELETE\");
    ajax(path, \"GET\");
    ajax(`/clients/${path}`, \"GET\");
    upload(\"/clients/{id}/logo\", \"file\", file);
    upload(\"/api/clients/{id}\", \"file\", file);
    // ian-lint-ignore --rule ajax-path: the route comes later
    ajax(\"/later\", \"GET\");
}
";
        assert_eq!(
            problems(service),
            [
                (2, "The path `/client` is not a route in `api/src/router/api/client.rs`.".to_owned()),
                (3, "The route `/clients` in `api/src/router/api/client.rs` has no `DELETE` handler.".to_owned()),
                (4, "The path of `ajax` is not a string literal.".to_owned()),
                (5, "The path of `ajax` is not a string literal.".to_owned()),
                (7, "The route `/clients/{id}` in `api/src/router/api/client.rs` has no `POST` handler.".to_owned()),
            ]
        );
    }

    #[test]
    fn the_diagnostic_is_at_the_call() {
        let service = "export function clientListAjax() {\n    return ajax(\"/client\", \"GET\");\n}\n";
        let files = [("src/util/ajax/api/client.ts", service), ("../backend/src/router/api/client.rs", HANDLERS)];
        let found = diagnose(&tree_of(&files), &[PathBuf::from("src"), PathBuf::from("../backend/src")]);
        let places: Vec<_> = found.iter().map(|item| (item.path.to_str(), item.line, item.column, item.problem.as_str())).collect();
        assert_eq!(
            places,
            [(
                Some("src/util/ajax/api/client.ts"),
                2,
                12,
                "The path `/client` is not a route in `../backend/src/router/api/client.rs`."
            )]
        );
    }
}
