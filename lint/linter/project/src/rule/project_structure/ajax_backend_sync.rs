use std::collections::BTreeMap;
use std::path::Path;

use oxc_ast::AstKind;
use oxc_ast::ast::Argument;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::Statement;
use syn::Ident;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::File;
use ian_lint_core::file::case::Case;
use ian_lint_core::file::path::PathExt as _;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

use crate::file::path::FePathExt as _;
use crate::file::path::PathExt as _;
use crate::file::rs::RsFileExt as _;
use crate::file::rs::serde::serde_tag_fields;
use crate::file::ts::ext::CallExpressionExt as _;
use crate::file::type_sync::DifferenceKind;
use crate::file::type_sync::TypeSync;

pub const RULE: Rule = Rule {
    id: "ajax-backend-sync",
    reason: Some(
        "The ajax files have the paths and the names of the route files of the backend. Thus a reader finds the handler of a call by its name, and a call that does not agree with its route is an error before it runs.",
    ),
};

pub fn diagnose(frontend: &FileTree, backend: &FileTree) -> Vec<Diagnostic> {
    let serde_tag_fields = serde_tag_fields(backend);
    let mut diagnostics = Vec::new();
    for ajax_file_path in frontend.files_below(Path::new("src/util/ajax")) {
        let Some(ajax_file) = frontend.get(ajax_file_path).and_then(File::ts) else { continue };
        diagnostics.extend(diagnose_file_name(ajax_file_path));
        if let Ok(path_in_api) = ajax_file_path.strip_prefix("src/util/ajax/api")
            && ajax_file_path.is_source()
        {
            diagnostics.extend(diagnose_ajax_file(ajax_file_path, path_in_api, ajax_file, backend, &serde_tag_fields));
        }
    }
    diagnostics
}

fn diagnose_file_name(ajax_file_path: &Path) -> Vec<Diagnostic> {
    let stem = ajax_file_path.stem().unwrap_or_default();
    if Case::Kebab.matches(stem) {
        return Vec::new();
    }
    let problem = format!("The file name `{stem}` is not `kebab-case`.");
    let fix = format!("Rename the file to `{}`, and update the imports.", Case::Kebab.convert(stem));
    vec![Diagnostic::ian_lint(ajax_file_path, 1, 1, RULE, problem, fix)]
}

/// Checks a file in `util/ajax/api` against its route file. `path_in_api` is the path of the file in that folder.
fn diagnose_ajax_file(ajax_file_path: &Path, path_in_api: &Path, ajax_file: &TsFile, backend: &FileTree, serde_tag_fields: &BTreeMap<&'static Ident, String>) -> Vec<Diagnostic> {
    let route_file_path = Path::new("src/router/api").join(path_in_api.rust_path());
    let Some(route_file) = backend.get(&route_file_path).and_then(File::rs) else {
        let problem = format!("The ajax file has no backend route file `{}`.", route_file_path.display());
        let fix = "Remove the file. Put each call that you use in the ajax file with the path of its route file, with `-` for each `_`.";
        return vec![Diagnostic::ian_lint(ajax_file_path, 1, 1, RULE, problem, fix)];
    };
    let mut diagnostics = diagnose_functions(ajax_file_path, path_in_api, ajax_file, &route_file_path, route_file);
    diagnostics.extend(diagnose_calls(ajax_file_path, ajax_file, &route_file_path, route_file));
    diagnostics.extend(diagnose_types(ajax_file_path, ajax_file, &route_file_path, route_file, serde_tag_fields));
    diagnostics
}

/// The name of each exported function is the path of the file, the name of the handler, and `Ajax`.
fn diagnose_functions(ajax_file_path: &Path, path_in_api: &Path, ajax_file: &TsFile, route_file_path: &Path, route_file: &RsFile) -> Vec<Diagnostic> {
    let module_path = path_in_api.with_extension("");
    let name_prefix = Case::Camel.convert(&module_path.to_string_lossy().replace('/', "-"));
    let name_fix = "Name the function from the path of the file and the name of the handler, and end the name with `Ajax`.";

    let mut diagnostics = Vec::new();
    let mut has_function = false;
    for (is_exported, function) in ajax_file.functions() {
        let Some(id) = &function.id else { continue };
        if !is_exported {
            continue;
        }
        has_function = true;
        let function_name = id.name.as_str();
        let (line, column) = ajax_file.position(function.span.start);

        // `clientsListAjax` in `client.ts` starts with `client`, but the handler part does not start a new word.
        let handler_in_name = function_name
            .strip_prefix(name_prefix.as_str())
            .and_then(|rest| rest.strip_suffix("Ajax"))
            .filter(|part| !part.starts_with(char::is_lowercase));
        let Some(handler_in_name) = handler_in_name else {
            let problem = format!("The function `{function_name}` does not have a name that starts with `{name_prefix}` and ends with `Ajax`.");
            diagnostics.push(Diagnostic::ian_lint(ajax_file_path, line, column, RULE, problem, name_fix));
            continue;
        };

        // `accountLogoutAjax` in `account/logout.ts` calls the handler `logout`.
        let handler_in_name = if handler_in_name.is_empty() { module_path.name().unwrap_or_default() } else { handler_in_name };
        let handler_name = Case::Snake.convert(handler_in_name);
        let has_handler = route_file.handlers().any(|handler| handler.sig.ident == handler_name);
        if !has_handler {
            let problem = format!("The function `{function_name}` has no handler `{handler_name}` in the backend file `{}`.", route_file_path.display());
            let fix = "Name the function from the handler, or add the handler to the route file.";
            diagnostics.push(Diagnostic::ian_lint(ajax_file_path, line, column, RULE, problem, fix));
        }
    }
    if !has_function {
        let problem = format!("The file has no exported function with a name that starts with `{name_prefix}` and ends with `Ajax`.");
        diagnostics.push(Diagnostic::ian_lint(ajax_file_path, 1, 1, RULE, problem, name_fix));
    }
    diagnostics
}

/// The path and the method of each `ajax` and `upload` call are a route of the route file.
fn diagnose_calls(ajax_file_path: &Path, ajax_file: &TsFile, route_file_path: &Path, route_file: &RsFile) -> Vec<Diagnostic> {
    let methods_by_route = route_file.methods_by_route();
    let mut diagnostics = Vec::new();
    for node in ajax_file.semantic.nodes().iter() {
        let AstKind::CallExpression(call) = node.kind() else { continue };
        let Some(plain_callee) = call.plain_callee() else { continue };
        if !matches!(plain_callee, "ajax" | "upload") {
            continue;
        }
        let (line, column) = ajax_file.position(call.span.start);

        let Some(Argument::StringLiteral(url_literal)) = call.arguments.first() else {
            let problem = format!("The path of `{plain_callee}` is not a string literal.");
            let fix = "Write the path of the route as a string literal.";
            diagnostics.push(Diagnostic::ian_lint(ajax_file_path, line, column, RULE, problem, fix));
            continue;
        };
        let mut url = ajax_file.string(url_literal);
        let mut call_method = None;
        if plain_callee == "upload" {
            // `ajax` adds `/api` to its path, and `upload` does not.
            url = url.strip_prefix("/api").unwrap_or(url);
            call_method = Some("POST");
        } else if let Some(Argument::StringLiteral(method_literal)) = call.arguments.get(1) {
            call_method = Some(ajax_file.string(method_literal));
        }

        let Some(route_methods) = methods_by_route.get(url) else {
            let problem = format!("The path `{url}` is not a route in the backend file `{}`.", route_file_path.display());
            let fix = "Use the path of a route of the route file.";
            diagnostics.push(Diagnostic::ian_lint(ajax_file_path, line, column, RULE, problem, fix));
            continue;
        };
        if let Some(call_method) = call_method
            && !route_methods.contains(&call_method.to_ascii_lowercase())
        {
            let problem = format!("The route `{url}` in the backend file `{}` has no `{call_method}` handler.", route_file_path.display());
            let fix = "Use the method of the route.";
            diagnostics.push(Diagnostic::ian_lint(ajax_file_path, line, column, RULE, problem, fix));
        }
    }
    diagnostics
}

/// Each exported type is an interface or an enum. It is a struct or an enum of the route file, and agrees with it.
fn diagnose_types(ajax_file_path: &Path, ajax_file: &TsFile, route_file_path: &Path, route_file: &RsFile, serde_tag_fields: &BTreeMap<&'static Ident, String>) -> Vec<Diagnostic> {
    let type_sync = TypeSync {
        ts_path: ajax_file_path,
        ts: ajax_file,
        rs: route_file,
        serde_tag_fields,
    };
    let route_file_display = route_file_path.display();
    let mut diagnostics = Vec::new();
    for statement in &ajax_file.semantic.nodes().program().body {
        let Statement::ExportDeclaration(export) = statement else { continue };
        if let Declaration::TSTypeAliasDeclaration(alias) = &export.declaration {
            let (line, column) = ajax_file.position(export.span.start);
            let problem = format!("The exported type `{}` is a type alias.", alias.id.name);
            let fix = "Write an interface for a struct of the route file, or an enum for an enum of the route file.";
            diagnostics.push(Diagnostic::ian_lint(ajax_file_path, line, column, RULE, problem, fix));
            continue;
        }
        let type_id = if let Declaration::TSInterfaceDeclaration(interface) = &export.declaration {
            &interface.id
        } else if let Declaration::TSEnumDeclaration(declaration) = &export.declaration {
            &declaration.id
        } else {
            continue;
        };
        let type_name = type_id.name.as_str();
        if let Some(backend_type) = route_file.find_type(type_name) {
            let differences = type_sync.compare(&export.declaration, backend_type).unwrap_or_default();
            for difference in differences {
                let (line, column) = (difference.line, difference.column);
                match difference.kind {
                    DifferenceKind::OnlyInBackend(member) => {
                        let problem = format!("The type `{type_name}` does not have `{member}` of the backend file `{route_file_display}`.");
                        let fix = format!("Add `{member}` to the type.");
                        diagnostics.push(Diagnostic::ian_lint(ajax_file_path, line, column, RULE, problem, fix));
                    }
                    DifferenceKind::OnlyInFrontend(member) => {
                        let problem = format!("`{member}` of the type `{type_name}` is not in the backend file `{route_file_display}`.");
                        let fix = format!("Remove `{member}`, or add it to the backend type.");
                        diagnostics.push(Diagnostic::ian_lint(ajax_file_path, line, column, RULE, problem, fix));
                    }
                    DifferenceKind::FieldType { field, actual, expected } => {
                        let problem = format!("The field `{field}` of `{type_name}` has the type `{actual}`, but the backend file `{route_file_display}` gives `{expected}`.");
                        let fix = format!("Write `{field}: {expected}`.");
                        diagnostics.push(Diagnostic::ian_lint(ajax_file_path, line, column, RULE, problem, fix));
                    }
                    DifferenceKind::NoSharedType { field, name: shared_type } => {
                        let problem = format!("The type `{shared_type}` of the field `{field}` is not imported from `util/ajax/shared-type`.");
                        let fix = format!("Put `{shared_type}` in `util/ajax/shared-type.ts`, and import it from there.");
                        diagnostics.push(Diagnostic::ian_lint(ajax_file_path, line, column, RULE, problem, fix));
                    }
                }
            }
            continue;
        }
        let (line, column) = ajax_file.position(export.span.start);
        let problem = format!("The type `{type_name}` is not a struct or an enum in the backend file `{route_file_display}`.");
        let fix = "Give the type the name of its struct or its enum in the route file. If it is a view of the backend, move it to `util/ajax/view`.";
        diagnostics.push(Diagnostic::ian_lint(ajax_file_path, line, column, RULE, problem, fix));
    }
    diagnostics
}
