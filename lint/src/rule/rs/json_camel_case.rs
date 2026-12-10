// The type `{name}` in the `Json` {request} of the handler is not camelCase.
// Add `#[serde(rename_all = "camelCase")]` to the type.
// Why a lint rule: Each JSON request and response uses the same key case.

use std::path::{Path, PathBuf};

use syn::token::Paren;
use syn::{
    Attribute, FnArg, GenericArgument, Item, ItemFn, PathArguments, ReturnType, Type, TypePath,
};

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "json-camel-case",
    reason: "Each JSON request and response uses the same key case.",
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

fn check_type(
    ty: &Type,
    response: bool,
    items: &[Item],
    path: &Path,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Type::Path(TypePath {
        path: type_path, ..
    }) = ty
    else {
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

fn check_named(
    ty: &Type,
    response: bool,
    items: &[Item],
    path: &Path,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Type::Path(TypePath {
        path: type_path, ..
    }) = ty
    else {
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
        diagnostics.push(Diagnostic::new(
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
    let args = match arguments {
        PathArguments::AngleBracketed(args) => Some(&args.args),
        _ => None,
    };
    args.into_iter().flatten().filter_map(|arg| match arg {
        GenericArgument::Type(ty) => Some(ty),
        _ => None,
    })
}

fn local_type<'a>(item: &'a Item, name: &syn::Ident) -> Option<(&'a [Attribute], &'a syn::Ident)> {
    match item {
        Item::Struct(item) if item.ident == *name => Some((&item.attrs, &item.ident)),
        Item::Enum(item) if item.ident == *name => Some((&item.attrs, &item.ident)),
        _ => None,
    }
}

fn camel_case(attrs: &[Attribute], response: bool) -> bool {
    let direction = if response { "serialize" } else { "deserialize" };
    let mut found = false;
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("serde")) {
        let _ = attr.parse_nested_meta(|meta| {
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
