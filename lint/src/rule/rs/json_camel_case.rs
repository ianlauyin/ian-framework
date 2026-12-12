// The type `{name}` in the `Json` {request} of the handler is not camelCase.
// Add `#[serde(rename_all = "camelCase")]` to the type.
// Why a lint rule: Each JSON request and response uses the same key case.

use std::path::{Path, PathBuf};

use syn::token::Paren;
use syn::{Attribute, FnArg, GenericArgument, Item, ItemEnum, ItemFn, ItemStruct, PathArguments, ReturnType, Type, TypePath};

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "json-camel-case",
    reason: Some("Each JSON request and response uses the same key case."),
};

pub fn diagnose(path: &Path, file: &RsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = Place::new(path, srcs);
    let parts = place.parts();
    let Some((_, folders)) = parts.split_last() else {
        return Vec::new();
    };
    if place.in_folder("tests") || !folders.contains(&"router") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for item in &file.ast.items {
        let Item::Fn(handler) = item else {
            continue;
        };
        if handler.sig.asyncness.is_some() {
            check_handler(handler, &file.ast.items, path, &mut diagnostics);
        }
    }
    diagnostics
}

fn check_handler(handler: &ItemFn, items: &[Item], path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    for arg in &handler.sig.inputs {
        if let FnArg::Typed(arg) = arg {
            check_type(&arg.ty, false, items, path, diagnostics);
        }
    }
    if let ReturnType::Type(_, ty) = &handler.sig.output {
        check_type(ty, true, items, path, diagnostics);
    }
}

fn check_type(ty: &Type, response: bool, items: &[Item], path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    let Type::Path(TypePath { path: type_path, .. }) = ty else {
        return;
    };
    let Some(last) = type_path.segments.last() else {
        return;
    };
    let json = last.ident == "Json";
    for arg in generic_types(&last.arguments) {
        if json {
            check_named(arg, response, items, path, diagnostics);
        } else {
            check_type(arg, response, items, path, diagnostics);
        }
    }
}

fn check_named(ty: &Type, response: bool, items: &[Item], path: &Path, diagnostics: &mut Vec<Diagnostic>) {
    let Type::Path(TypePath { path: type_path, .. }) = ty else {
        return;
    };
    let Some(last) = type_path.segments.last() else {
        return;
    };
    for arg in generic_types(&last.arguments) {
        check_named(arg, response, items, path, diagnostics);
    }
    let Some((attrs, ident)) = items.iter().find_map(|item| local_type(item, &last.ident)) else {
        return;
    };
    if !camel_case(attrs, response) {
        let (name, request) = (ident, if response { "response" } else { "request" });
        let (line, column) = position(ident.span());
        diagnostics.push(Diagnostic::ian_lint(
            path,
            line,
            column,
            RULE,
            format!("The type `{name}` in the `Json` {request} of the handler is not camelCase."),
            "Add `#[serde(rename_all = \"camelCase\")]` to the type.",
        ));
    }
}

fn generic_types(arguments: &PathArguments) -> impl Iterator<Item = &Type> {
    let args = if let PathArguments::AngleBracketed(args) = arguments { Some(&args.args) } else { None };
    args.into_iter().flatten().filter_map(|arg| if let GenericArgument::Type(ty) = arg { Some(ty) } else { None })
}

fn local_type<'a>(item: &'a Item, name: &syn::Ident) -> Option<(&'a [Attribute], &'a syn::Ident)> {
    if let Item::Struct(ItemStruct { attrs, ident, .. }) | Item::Enum(ItemEnum { attrs, ident, .. }) = item
        && ident == name
    {
        Some((attrs, ident))
    } else {
        None
    }
}

fn camel_case(attrs: &[Attribute], response: bool) -> bool {
    let direction = if response { "serialize" } else { "deserialize" };
    let mut found = false;
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("serde")) {
        let _: syn::Result<()> = attr.parse_nested_meta(|meta| {
            if !meta.path.is_ident("rename_all") {
                if meta.input.peek(syn::Token![=]) {
                    meta.value()?.parse::<syn::Expr>()?;
                } else if meta.input.peek(Paren) {
                    let content;
                    syn::parenthesized!(content in meta.input);
                    content.parse::<proc_macro2::TokenStream>()?;
                }
                return Ok(());
            }
            if meta.input.peek(syn::Token![=]) {
                found |= meta.value()?.parse::<syn::LitStr>()?.value() == "camelCase";
                return Ok(());
            }
            meta.parse_nested_meta(|inner| {
                let value = inner.value()?.parse::<syn::LitStr>()?.value();
                found |= inner.path.is_ident(direction) && value == "camelCase";
                Ok(())
            })
        });
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::rs::tests::with_source;
    use std::path::{Path, PathBuf};

    fn srcs() -> Vec<PathBuf> {
        vec![PathBuf::from("api/src")]
    }

    const PATH: &str = "api/src/router/api/account/login.rs";

    #[test]
    fn camel_case_json_types_pass() {
        let source = "\
#[derive(Deserialize)]
#[serde(rename_all = \"camelCase\")]
struct LoginRequest {}

#[derive(Serialize)]
#[serde(rename_all(serialize = \"camelCase\"))]
struct LoginResponse {}

#[derive(Serialize)]
#[serde(deny_unknown_fields, rename_all = \"camelCase\")]
struct Item {}

async fn login(Json(request): Json<LoginRequest>) -> Result<Json<Vec<Item>>, Exception> {}

async fn other() -> Json<LoginResponse> {}

async fn external(Json(value): Json<serde_json::Value>) {}
";
        assert!(with_source(Path::new(PATH), source, &srcs(), diagnose).is_empty());
    }

    #[test]
    fn a_json_type_without_camel_case_fails() {
        let source = "\
#[derive(Deserialize)]
struct LoginRequest {}

#[derive(Serialize)]
#[serde(rename_all = \"snake_case\")]
struct Item {}

async fn login(Json(request): Json<LoginRequest>) -> Result<Json<Vec<Item>>, Exception> {}
";
        let found = with_source(Path::new(PATH), source, &srcs(), diagnose);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].rule.id, "json-camel-case");
        assert_eq!(found[0].line, 2);
        assert_eq!(found[0].problem, "The type `LoginRequest` in the `Json` request of the handler is not camelCase.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Add `#[serde(rename_all = \"camelCase\")]` to the type.");
        assert_eq!(found[1].line, 6);
        assert_eq!(found[1].problem, "The type `Item` in the `Json` response of the handler is not camelCase.");
    }

    #[test]
    fn only_the_direction_of_the_use_is_checked() {
        let source = "\
#[serde(rename_all(serialize = \"camelCase\"))]
struct Body {}

async fn login(Json(request): Json<Body>) {}
";
        assert_eq!(with_source(Path::new(PATH), source, &srcs(), diagnose).len(), 1);
    }

    #[test]
    fn a_file_outside_a_router_folder_passes() {
        let source = "struct Body {}\n\nasync fn find(Json(body): Json<Body>) {}\n";
        for path in ["api/src/db/account.rs", "api/src/tests/router/login.rs"] {
            assert!(with_source(Path::new(path), source, &srcs(), diagnose).is_empty());
        }
    }
}
