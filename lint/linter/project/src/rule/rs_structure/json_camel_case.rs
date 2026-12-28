use std::collections::HashSet;
use std::collections::VecDeque;
use std::iter;

use syn::Fields;
use syn::FnArg;
use syn::Ident;
use syn::ReturnType;
use syn::Type;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::File;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file::rs::node::Node;
use ian_lint_core::file::rs::position::SpannedExt as _;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::lint_ignore::filter_diagnostics;
use ian_lint_core::lint::rule::Rule;

use crate::file::path::BePathExt as _;
use crate::file::rs::NodeExt as _;
use crate::file::rs::RsFileExt as _;
use crate::file::rs::TypeItem;
use crate::file::rs::serde::Direction;
use crate::file::rs::serde::SerdeAttrs;

pub const RULE: Rule = Rule {
    id: "json-camel-case",
    reason: Some("Each JSON request and response uses the same key case."),
};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Body {
    Request,
    Response,
}

/// Finds each type that a handler has in `Json<...>`, and each type in the fields of these types.
/// A type is in the file that names it, or in the crate file that it is imported from.
pub fn diagnose(files: &FileTree) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    // Each entry is the name of a type, the file that names it, and the body that has it.
    let mut names = VecDeque::new();
    for (path, file) in files.files() {
        let File::Rs { rs: router, .. } = file else { continue };
        if path.starts_with("src") && path.is_router() {
            names.extend(json_types(router).into_iter().map(|(name, body)| (path.to_path_buf(), router, name, body)));
        }
    }

    // A type can contain itself.
    let mut visited = HashSet::new();
    while let Some((user_path, user, name, body)) = names.pop_front() {
        let mut paths = iter::once(user_path).chain(user.imported_paths(name));
        let Some((path, source, rs, item)) = paths.find_map(|path| {
            let File::Rs { source, rs } = files.get(&path)? else { return None };
            Some((path, source, rs, rs.find_type(name)?))
        }) else {
            continue;
        };
        if !visited.insert((path.clone(), name, body)) {
            continue;
        }
        names.extend(field_types(item).into_iter().map(|inner| (path.clone(), rs, inner, body)));

        let (body_name, direction) = match body {
            Body::Request => ("request", Direction::Deserialize),
            Body::Response => ("response", Direction::Serialize),
        };
        if !has_keys(item) || SerdeAttrs::new(item.attrs()).text("rename_all", direction).as_deref() == Some("camelCase") {
            continue;
        }
        let ident = item.ident();
        let (line, column) = ident.position();
        let diagnostic = Diagnostic::ian_lint(
            &path,
            line,
            column,
            RULE,
            format!("The type `{ident}` in the `Json` {body_name} of the handler is not camelCase."),
            "Add `#[serde(rename_all = \"camelCase\")]` to the type.",
        );
        // The core does not apply the ignore comments to the diagnostics of a structure rule.
        diagnostics.extend(filter_diagnostics(vec![diagnostic], source));
    }
    diagnostics
}

/// A tuple struct, and an enum with only unit variants, give a value with no keys.
fn has_keys(item: TypeItem) -> bool {
    match item {
        TypeItem::Struct(item) => !matches!(item.fields, Fields::Unnamed(_)),
        TypeItem::Enum(_) => !item.is_unit_enum(),
    }
}

/// The name of each type in the fields.
fn field_types(item: TypeItem) -> Vec<&'static Ident> {
    item.fields().into_iter().flat_map(|field| Node::names_of_type(&field.ty)).collect()
}

/// The name of each type in `Json<...>` of each handler, with the body that has it.
fn json_types(router: &RsFile) -> Vec<(&'static Ident, Body)> {
    let mut types = Vec::new();
    for handler in router.handlers() {
        for arg in &handler.sig.inputs {
            if let FnArg::Typed(arg) = arg {
                types.extend(names_in_json(&arg.ty).map(|name| (name, Body::Request)));
            }
        }
        if let ReturnType::Type(_, ty) = &handler.sig.output {
            types.extend(names_in_json(ty).map(|name| (name, Body::Response)));
        }
    }
    types
}

/// `Vec` and `Item` for `Result<Json<Vec<Item>>, Exception>`.
fn names_in_json(ty: &'static Type) -> impl Iterator<Item = &'static Ident> {
    Node::of_type(ty)
        .into_iter()
        .filter_map(|node| node.last_segment())
        .filter(|segment| segment.ident == "Json")
        .flat_map(|json| Node::of_arguments(&json.arguments))
        .filter_map(|node| node.last_segment())
        .map(|segment| &segment.ident)
}

#[cfg(test)]
mod tests {
    use ian_lint_core::file::rs::RsFile;

    use super::Body;
    use super::field_types;
    use super::has_keys;
    use super::json_types;

    use crate::file::rs::RsFileExt as _;

    #[test]
    fn has_keys_is_false_for_a_tuple_struct_and_an_enum_with_only_unit_variants() {
        let file = RsFile::parse("struct A { b: u8 }\nstruct B(u8);\nenum C { D, E }\nenum F { G, H(u8) }").unwrap();
        assert_eq!(["A", "B", "C", "F"].map(|name| has_keys(file.find_type(name).unwrap())), [true, false, false, true]);
    }

    #[test]
    fn field_types_are_the_types_in_the_fields_and_in_the_variants() {
        let source = "\
struct A {
    b: Vec<B>,
    c: C,
}
enum D {
    E(E),
    F { g: G },
}
";
        let file = RsFile::parse(source).unwrap();
        let types = |name: &str| -> Vec<String> { field_types(file.find_type(name).unwrap()).iter().map(ToString::to_string).collect() };
        assert_eq!(types("A"), ["Vec", "B", "C"]);
        assert_eq!(types("D"), ["E", "G"]);
    }

    #[test]
    fn json_types_are_only_in_the_json_of_a_handler() {
        let source = "async fn a(id: Path<Id>, Json(form): Json<Form>) -> Result<Json<Vec<Item>>, Exception> {}\nfn b() -> Json<Other> {}";
        let types = json_types(&RsFile::parse(source).unwrap());
        let types: Vec<_> = types.iter().map(|(name, body)| (name.to_string(), *body == Body::Request)).collect();
        assert_eq!(types, [("Form".to_owned(), true), ("Vec".to_owned(), false), ("Item".to_owned(), false)]);
    }
}
