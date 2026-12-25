use std::path::Path;

use oxc_ast::AstKind;
use oxc_ast::ast::Argument;
use oxc_ast::ast::Expression;
use std::collections::BTreeMap;
use syn::Expr;
use syn::ExprLit;
use syn::Lit;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::File;
use ian_lint_core::file::path::PathExt as _;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file::rs::node::Node;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::lint_ignore::filter_diagnostics;
use ian_lint_core::lint::rule::Rule;

use crate::project_structure::source::has_source;
use crate::project_structure::source::is_source;

pub const RULE: Rule = Rule {
    id: "ajax-path",
    reason: Some("A call with a path or a method that the handler file does not have fails only at run time."),
};

const AJAX: &str = "ajax";
const UPLOAD: &str = "upload";
/// `upload` does not add this to its path.
const UPLOAD_PREFIX: &str = "/api";
const METHODS: &[&str] = &["get", "post", "put", "delete", "patch"];

pub fn diagnose(frontend: &FileTree, backend: &FileTree) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let router = Path::new("src/router/api");
    let api = Path::new("src/util/ajax/api");
    for ts_path in frontend.files_below(api) {
        let Some(File::Ts { ts }) = frontend.get(ts_path) else { continue };
        let Ok(relative) = ts_path.strip_prefix(api) else { continue };
        if !is_source(ts_path) || !ts_path.name().is_some_and(|name| name.ends_with(".ts")) {
            continue;
        }
        // `ajax-tree` reports a service file with no handler file.
        let Some((rs_path, rs)) = relative.ancestors().find_map(|place| {
            // A file with a folder of the same name adjacent to it is a module file.
            if has_source(backend, &router.join(place.with_extension(""))) {
                return None;
            }
            let rs_path = router.join(place.with_extension("rs"));
            let File::Rs { rs, .. } = backend.get(&rs_path)? else { return None };
            Some((Path::new("backend").join(rs_path), rs))
        }) else {
            continue;
        };
        let routes = routes(rs);
        let handler_file = rs_path.display();
        let mut found = Vec::new();
        for node in ts.semantic.nodes().iter() {
            let AstKind::CallExpression(call) = node.kind() else { continue };
            let Expression::Identifier(callee) = &call.callee else { continue };
            let function = callee.name.as_str();
            if function != AJAX && function != UPLOAD {
                continue;
            }
            let (line, column) = ts.position(call.span.start);
            let mut arguments = call.arguments.iter();
            let Some(Argument::StringLiteral(text)) = arguments.next() else {
                found.push(Diagnostic::ian_lint(
                    ts_path,
                    line,
                    column,
                    RULE,
                    format!("The path of `{function}` is not a string literal."),
                    "Write the path of the route as a string literal.",
                ));
                continue;
            };
            let text = ts.string(text);
            let (path, method) = if function == UPLOAD {
                (text.strip_prefix(UPLOAD_PREFIX).unwrap_or(text), Some("post".to_owned()))
            } else if let Some(Argument::StringLiteral(method)) = arguments.next() {
                (text, Some(ts.string(method).to_ascii_lowercase()))
            } else {
                (text, None)
            };
            let Some(methods) = routes.get(path) else {
                found.push(Diagnostic::ian_lint(
                    ts_path,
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
                    ts_path,
                    line,
                    column,
                    RULE,
                    format!("The route `{path}` in `{handler_file}` has no `{}` handler.", method.to_ascii_uppercase()),
                    "Use the method of the route.",
                ));
            }
        }
        diagnostics.extend(filter_diagnostics(found, ts.semantic.source_text()));
    }
    diagnostics
}

/// The methods of each path in `.route("/path", get(a).post(b))`.
fn routes(file: &RsFile) -> BTreeMap<String, Vec<String>> {
    let mut routes: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for node in &file.nodes {
        let Node::MethodCall(route) = node else { continue };
        let mut args = route.args.iter();
        if route.method == "route"
            && let Some(Expr::Lit(ExprLit { lit: Lit::Str(path), .. })) = args.next()
            && let Some(handlers) = args.next()
        {
            let methods = Node::of_expr(handlers).into_iter().filter_map(|handler| {
                let name = if let Node::Call(call) = handler
                    && let Expr::Path(function) = &*call.func
                {
                    function.path.segments.last()?.ident.to_string()
                } else if let Node::MethodCall(call) = handler {
                    call.method.to_string()
                } else {
                    return None;
                };
                METHODS.contains(&name.as_str()).then_some(name)
            });
            routes.entry(path.value()).or_default().extend(methods);
        }
    }
    routes
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use ian_lint_core::file::File;

    use super::diagnose;

    use crate::project_structure::tests::check;
    use crate::tests::tree_of;

    const HANDLERS: &str = "\
fn client() -> Router {
    Router::new()
        .route(\"/clients\", get(list).post(create))
        .route(\"/clients/{id}\", routing::put(update))
        .route(\"/clients/{id}/logo\", post(logo))
}
";

    fn problems(service: &str) -> Vec<(u32, String)> {
        let files = [("src/util/ajax/api/client.ts", service), ("backend/src/router/api/client.rs", HANDLERS)];
        let found = check(diagnose, &tree_of(&files));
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
                (2, "The path `/client` is not a route in `backend/src/router/api/client.rs`.".to_owned()),
                (3, "The route `/clients` in `backend/src/router/api/client.rs` has no `DELETE` handler.".to_owned()),
                (4, "The path of `ajax` is not a string literal.".to_owned()),
                (5, "The path of `ajax` is not a string literal.".to_owned()),
                (7, "The route `/clients/{id}` in `backend/src/router/api/client.rs` has no `POST` handler.".to_owned()),
            ]
        );
    }

    #[test]
    fn the_diagnostic_is_at_the_call() {
        let service = "export function clientListAjax() {\n    return ajax(\"/client\", \"GET\");\n}\n";
        let files = [("src/util/ajax/api/client.ts", service), ("backend/src/router/api/client.rs", HANDLERS)];
        let found = check(diagnose, &tree_of(&files));
        let places: Vec<_> = found.iter().map(|item| (item.path.to_str(), item.line, item.column, item.problem.as_str())).collect();
        assert_eq!(
            places,
            [(Some("src/util/ajax/api/client.ts"), 2, 12, "The path `/client` is not a route in `backend/src/router/api/client.rs`.")]
        );
    }

    #[test]
    fn the_handler_file_has_the_path_of_the_service_file_or_of_its_folder() {
        let service = "ajax(\"/none\", \"GET\");\n";
        let mut files = tree_of(&[
            ("src/util/ajax/api/client/policy/list.ts", service),
            ("src/util/ajax/api/client/global.d.ts", service),
            ("src/util/ajax/api/client/Form.tsx", service),
            ("src/util/ajax/api/account/other.ts", service),
            ("backend/src/router/api/client.rs", ""),
            ("backend/src/router/api/account.rs", ""),
            ("backend/src/router/api/account/login.rs", ""),
        ]);
        files.files.insert(Path::new("backend/src/router/api/client/README.md").to_path_buf(), File::Other.into());
        let found: Vec<_> = check(diagnose, &files).into_iter().map(|item| (item.path, item.problem)).collect();
        assert_eq!(
            found,
            [(
                Path::new("src/util/ajax/api/client/policy/list.ts").to_path_buf(),
                "The path `/none` is not a route in `backend/src/router/api/client.rs`.".to_owned()
            )]
        );
    }
}
