//! The comparison of a type in an ajax file with its backend type.

use std::collections::BTreeMap;
use std::path::Path;

use oxc_ast::ast::Declaration;
use oxc_ast::ast::Function;
use oxc_ast::ast::TSEnumDeclaration;
use oxc_ast::ast::TSInterfaceDeclaration;
use oxc_ast::ast::TSPropertySignature;
use oxc_ast::ast::TSTypeAnnotation;
use syn::Fields;
use syn::FnArg;
use syn::Ident;
use syn::ItemEnum;
use syn::ItemFn;
use syn::ItemStruct;
use syn::PathSegment;
use syn::ReturnType;
use syn::Type;

use ian_lint_core::file::case::Case;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file::rs::node::Node;
use ian_lint_core::file::ts::TsFile;

use crate::file::json::JsonToTs;
use crate::file::json::first_argument;
use crate::file::path::FePathExt as _;
use crate::file::rs::RsFileExt as _;
use crate::file::rs::TypeItem;
use crate::file::rs::serde::SerdeAttrs;
use crate::file::rs::serde::serde_tag;
use crate::file::ts::TsFileExt as _;

pub(crate) const FE_SHARED_TYPE: &str = "src/util/ajax/shared-type";
pub(crate) const BE_SHARED_TYPE: &str = "src/shared_type";

/// A place in the ajax file that does not agree with the backend type.
pub(crate) struct TypeDifference {
    pub(crate) line: u32,
    pub(crate) column: u32,
    pub(crate) kind: DifferenceKind,
}

pub(crate) enum DifferenceKind {
    /// The name of a field, the value of an enum, or `request` for an ajax function.
    OnlyInBackend(String),
    /// The name of a field or the value of an enum.
    OnlyInFrontend(&'static str),
    FieldType {
        field: String,
        actual: String,
        expected: String,
    },
    /// The type is a type of the crate with type arguments, such as `Page<Item>`.
    Generic {
        field: String,
        name: &'static Ident,
    },
    /// The backend file imports the type from a crate file that is not in `BE_SHARED_TYPE`.
    NotShared {
        field: String,
        name: &'static Ident,
    },
    /// The ajax file does not import the type from `import`, the pair of its backend file.
    NotImported {
        field: String,
        name: &'static Ident,
        import: String,
    },
}

/// The field that serde adds to a struct in an enum with a tag: `category: PolicyPlanCategory.Life`.
pub(crate) struct TagField {
    name: String,
    ts_type: String,
}

/// An ajax file and the backend file that has its types.
pub(crate) struct TypeSync<'a> {
    pub(crate) ts_path: &'a Path,
    pub(crate) ts: &'a TsFile,
    pub(crate) rs: &'a RsFile,
}

impl TypeSync<'_> {
    /// The differences between an interface and a struct with named fields, or between two enums with only values. `None` if
    /// the two types are not such a pair with the same name. `tag` is the tag field of the struct.
    pub(crate) fn compare(&self, declaration: &Declaration<'static>, item: TypeItem, tag: Option<&TagField>) -> Option<Vec<TypeDifference>> {
        if *item.ident() != declaration.id()?.name.as_str() {
            return None;
        }
        let is_custom = |custom: &Ident| self.is_custom(custom);
        let json = JsonToTs::new(item.attrs(), &is_custom);
        if let Declaration::TSInterfaceDeclaration(interface) = declaration
            && let TypeItem::Struct(rs_struct) = item
            && matches!(rs_struct.fields, Fields::Named(_))
        {
            return Some(self.compare_struct(interface, rs_struct, &json, tag));
        }
        if let Declaration::TSEnumDeclaration(ts_enum) = declaration
            && let TypeItem::Enum(rs_enum) = item
        {
            return Some(self.compare_enum(ts_enum, json.enum_values(rs_enum)?));
        }
        None
    }

    /// The differences between an enum `{Enum}{Tag}`, such as `PaymentTermType`, and the values of the tag `type` of the backend
    /// enum `PaymentTerm`. `None` if the backend file has no enum with that name and that tag.
    pub(crate) fn compare_tag(&self, declaration: &Declaration<'static>) -> Option<Vec<TypeDifference>> {
        let Declaration::TSEnumDeclaration(ts_enum) = declaration else { return None };
        self.rs.types().find_map(|item| {
            let TypeItem::Enum(rs_enum) = item else { return None };
            let name = tag_enum_name(rs_enum, &serde_tag(rs_enum)?);
            let json = JsonToTs::new(&rs_enum.attrs, &|_| false);
            (ts_enum.id.name == name.as_str()).then(|| self.compare_enum(ts_enum, json.variant_names(rs_enum)))
        })
    }

    /// The differences between an ajax function and its handler: the type of the parameter `request`, and the return type. The
    /// name of the return type in a difference is `return`.
    pub(crate) fn compare_function(&self, function: &Function<'static>, handler: &'static ItemFn) -> Vec<TypeDifference> {
        let is_custom = |custom: &Ident| self.is_custom(custom);
        let json = JsonToTs::new(&[], &is_custom);
        let text = |annotation: Option<&TSTypeAnnotation<'static>>| annotation.map_or("unknown", |annotation| self.ts.text(&annotation.type_annotation)).to_owned();
        let mut differences = Vec::new();

        if let Some(ty) = request_type(handler) {
            let request = function.params.items.iter().find(|param| self.ts.text(&param.pattern) == "request");
            if let Some(request) = request {
                let start = request.span.start;
                differences.extend(self.wrong_places(start, "request", ty));
                let mut actual = text(request.type_annotation.as_deref());
                if request.optional {
                    actual.push_str(" | undefined");
                }
                let difference = json.ts_type(ty).and_then(|expected| self.different_type(start, "request".to_owned(), actual, expected));
                differences.extend(difference);
            } else {
                differences.push(self.difference(function.span.start, DifferenceKind::OnlyInBackend("request".to_owned())));
            }
        }

        let start = function.span.start;
        let expected = match response_body(handler) {
            Some(ResponseBody::Json(ty)) => {
                differences.extend(self.wrong_places(start, "return", ty));
                json.ts_type(ty)
            }
            Some(ResponseBody::Empty) => Some("null".to_owned()),
            None => None,
        };
        if let Some(expected) = expected {
            let actual = text(function.return_type.as_deref());
            differences.extend(self.different_type(start, "return".to_owned(), actual, format!("Promise<{expected}>")));
        }
        differences
    }

    fn compare_struct(&self, interface: &TSInterfaceDeclaration<'static>, item: &'static ItemStruct, json: &JsonToTs, tag: Option<&TagField>) -> Vec<TypeDifference> {
        let mut ts_fields = self.ts.interface_fields(interface);
        let mut differences = Vec::new();
        for (field_name, field) in json.fields(item) {
            let Some(property) = ts_fields.remove(field_name.as_str()) else {
                differences.push(self.difference(interface.span.start, DifferenceKind::OnlyInBackend(field_name)));
                continue;
            };
            let start = property.span.start;
            differences.extend(self.wrong_places(start, &field_name, &field.ty));
            let difference = json.field_type(field).and_then(|expected| self.different_property(property, field_name, expected));
            differences.extend(difference);
        }
        if let Some(TagField { name, ts_type }) = tag {
            if let Some(property) = ts_fields.remove(name.as_str()) {
                differences.extend(self.different_property(property, name.clone(), ts_type.clone()));
            } else {
                differences.push(self.difference(interface.span.start, DifferenceKind::OnlyInBackend(name.clone())));
            }
        }
        for (field_name, property) in ts_fields {
            differences.push(self.difference(property.span.start, DifferenceKind::OnlyInFrontend(field_name)));
        }
        differences
    }

    /// Each value of one side is on the other side.
    fn compare_enum(&self, ts_enum: &TSEnumDeclaration<'static>, values: Vec<String>) -> Vec<TypeDifference> {
        let members = ts_enum.body.members.iter();
        let mut ts_values: BTreeMap<_, _> = members.filter_map(|member| Some((self.ts.enum_value(member)?, member.span.start))).collect();
        let mut differences = Vec::new();
        for value in values {
            if ts_values.remove(value.as_str()).is_none() {
                differences.push(self.difference(ts_enum.span.start, DifferenceKind::OnlyInBackend(value)));
            }
        }
        for (value, start) in ts_values {
            differences.push(self.difference(start, DifferenceKind::OnlyInFrontend(value)));
        }
        differences
    }

    fn different_property(&self, property: &TSPropertySignature<'static>, field: String, expected: String) -> Option<TypeDifference> {
        let mut actual = self.ts.text(&property.type_annotation.as_ref()?.type_annotation).to_owned();
        if property.optional {
            actual.push_str(" | undefined");
        }
        self.different_type(property.span.start, field, actual, expected)
    }

    fn difference(&self, start: u32, kind: DifferenceKind) -> TypeDifference {
        let (line, column) = self.ts.position(start);
        TypeDifference { line, column, kind }
    }

    /// The type is a struct or an enum of the backend file, or a type that it imports from the crate.
    fn is_custom(&self, name: &Ident) -> bool {
        self.rs.find_type(name).is_some() || !self.rs.imported_paths(name).is_empty()
    }

    fn different_type(&self, start: u32, field: String, actual: String, expected: String) -> Option<TypeDifference> {
        // The formatter can write a long type on more than one line.
        let is_same = actual.split_whitespace().flat_map(str::chars).eq(expected.split_whitespace().flat_map(str::chars));
        (!is_same).then(|| self.difference(start, DifferenceKind::FieldType { field, actual, expected }))
    }

    fn wrong_places(&self, start: u32, field: &str, ty: &'static Type) -> Vec<TypeDifference> {
        let nodes = Node::of_type(ty);
        let kinds = nodes.iter().filter_map(Node::last_segment).filter_map(|segment| {
            let name = &segment.ident;
            if first_argument(segment).is_some() && self.is_custom(name) {
                return Some(DifferenceKind::Generic { field: field.to_owned(), name });
            }
            self.wrong_place(field, name)
        });
        kinds.map(|kind| self.difference(start, kind)).collect()
    }

    /// The difference of a type that the backend file imports from the crate, and that the ajax file does not import from the
    /// file with the same path.
    fn wrong_place(&self, field: &str, name: &'static Ident) -> Option<DifferenceKind> {
        let rs_path = self.rs.imported_paths(name).into_iter().next()?;
        let field = field.to_owned();
        let Some(import) = shared_type_import(&rs_path) else {
            return Some(DifferenceKind::NotShared { field, name });
        };
        let target = Path::new("src").join(&import);
        let mut paths = self.ts.imports().map(|(_, path)| path);
        let is_imported = paths.any(|path| {
            let is_target = self.ts_path.import_target(path).is_some_and(|found| found.with_extension("") == target);
            is_target && self.ts.named_imports(path).any(|(imported, _)| *name == *imported)
        });
        (!is_imported).then_some(DifferenceKind::NotImported { field, name, import })
    }
}

enum ResponseBody {
    Json(&'static Type),
    Empty,
}

/// `Item` for the parameter `Json(request): Json<Item>` of a handler.
fn request_type(handler: &'static ItemFn) -> Option<&'static Type> {
    handler.sig.inputs.iter().find_map(|input| {
        let FnArg::Typed(input) = input else { return None };
        last_segment(&input.ty).filter(|segment| segment.ident == "Json").and_then(first_argument)
    })
}

/// The body of the response of a handler. In a tuple, only the last item can be a body. `None` for a type that does not show
/// its body, such as `impl IntoResponse`.
fn response_body(handler: &'static ItemFn) -> Option<ResponseBody> {
    let ReturnType::Type(_, output) = &handler.sig.output else { return None };
    let mut ty = &**output;
    if let Some(result) = last_segment(ty).filter(|segment| segment.ident == "Result") {
        ty = first_argument(result)?;
    }
    if let Type::Tuple(tuple) = ty {
        ty = tuple.elems.last()?;
    }
    let segment = last_segment(ty)?;
    if segment.ident == "Json" {
        return first_argument(segment).map(ResponseBody::Json);
    }
    (segment.ident == "StatusCode" || segment.ident == "HeaderMap").then_some(ResponseBody::Empty)
}

fn last_segment(ty: &Type) -> Option<&PathSegment> {
    if let Type::Path(path) = ty { path.path.segments.last() } else { None }
}

/// The tag field of each struct in a variant of the enum, by the name of the struct.
pub(crate) fn tag_fields(item: &'static ItemEnum) -> Vec<(&'static Ident, TagField)> {
    // With `content`, the tag is adjacent to the data and not in it.
    let Some(tag) = serde_tag(item).filter(|_| !SerdeAttrs::new(&item.attrs).has(&["content"])) else {
        return Vec::new();
    };
    let enum_name = tag_enum_name(item, &tag);
    let variants = item.variants.iter().filter(|variant| matches!(variant.fields, Fields::Unnamed(_)));
    let structs = variants.flat_map(|variant| {
        let names = variant.fields.iter().flat_map(|field| Node::names_of_type(&field.ty));
        names.map(|name| (name, &variant.ident))
    });
    let tag_field = |variant: &Ident| TagField {
        name: tag.clone(),
        ts_type: format!("{enum_name}.{variant}"),
    };
    structs.map(|(name, variant)| (name, tag_field(variant))).collect()
}

/// `PaymentTermType`, the frontend enum with the values of the tag `type` of `PaymentTerm`.
fn tag_enum_name(item: &ItemEnum, tag: &str) -> String {
    format!("{}{}", item.ident, Case::Pascal.convert(tag))
}

/// `util/ajax/shared-type/policy/life-plan` for the backend file `src/shared_type/policy/life_plan.rs`. `None` for a file that
/// is not in `BE_SHARED_TYPE`.
pub(crate) fn shared_type_import(rs_path: &Path) -> Option<String> {
    let path = rs_path.strip_prefix(BE_SHARED_TYPE).ok()?.with_extension("");
    Some(format!("util/ajax/shared-type/{}", path.to_string_lossy().replace('_', "-")))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::shared_type_import;

    #[test]
    fn shared_type_import_is_the_path_of_the_pair() {
        let import = shared_type_import(Path::new("src/shared_type/my_team/client_view.rs"));
        assert_eq!(import.as_deref(), Some("util/ajax/shared-type/my-team/client-view"));
        for path in ["src/shared_type.rs", "src/model/client.rs"] {
            assert_eq!(shared_type_import(Path::new(path)), None, "{path}");
        }
    }
}
