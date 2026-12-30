//! The comparison of a type in an ajax file with its backend type.

use std::collections::BTreeMap;
use std::path::Path;

use oxc_ast::ast::Declaration;
use oxc_ast::ast::TSEnumDeclaration;
use oxc_ast::ast::TSInterfaceDeclaration;
use syn::Fields;
use syn::Ident;
use syn::ItemStruct;

use ian_lint_core::file::case::Case;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file::rs::node::Node;
use ian_lint_core::file::ts::TsFile;

use crate::file::json::JsonToTs;
use crate::file::path::FePathExt as _;
use crate::file::rs::RsFileExt as _;
use crate::file::rs::TypeItem;
use crate::file::rs::serde::Direction;
use crate::file::rs::serde::SerdeAttrs;
use crate::file::ts::TsFileExt as _;

const SHARED_TYPE_FILE: &str = "src/util/ajax/shared-type.ts";

/// A place in the ajax file that does not agree with the backend type.
pub(crate) struct TypeDifference {
    pub(crate) line: u32,
    pub(crate) column: u32,
    pub(crate) kind: DifferenceKind,
}

pub(crate) enum DifferenceKind {
    /// The name of a field or the value of an enum.
    OnlyInBackend(String),
    /// The name of a field or the value of an enum.
    OnlyInFrontend(&'static str),
    FieldType {
        field: String,
        actual: String,
        expected: String,
    },
    /// `shared-type.ts` does not declare the type, or the file does not import it from there.
    NoSharedType {
        field: String,
        name: &'static Ident,
    },
}

/// An ajax file and the backend file that has its types.
pub(crate) struct TypeSync<'a> {
    pub(crate) ts_path: &'a Path,
    pub(crate) ts: &'a TsFile,
    pub(crate) rs: &'a RsFile,
    /// The tag of each struct in an enum with a tag.
    pub(crate) serde_tag_fields: &'a BTreeMap<&'static Ident, String>,
}

impl TypeSync<'_> {
    /// The differences between an interface and a struct with named fields, or between two enums with only values. `None` if
    /// the two types are not such a pair with the same name.
    pub(crate) fn compare(&self, declaration: &Declaration<'static>, item: TypeItem) -> Option<Vec<TypeDifference>> {
        if *item.ident() != declaration.id()?.name.as_str() {
            return None;
        }
        let is_custom = |custom: &Ident| self.is_shared(custom) == Some(false);
        let json = JsonToTs::new(item.attrs(), &is_custom);
        if let Declaration::TSInterfaceDeclaration(interface) = declaration
            && let TypeItem::Struct(rs_struct) = item
            && matches!(rs_struct.fields, Fields::Named(_))
        {
            return Some(self.compare_struct(interface, rs_struct, &json));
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
            let tag_in_name = ts_enum.id.name.as_str().strip_prefix(&rs_enum.ident.to_string())?;
            let tag = SerdeAttrs::new(&rs_enum.attrs).text("tag", Direction::of_type(&rs_enum.attrs))?;
            let json = JsonToTs::new(&rs_enum.attrs, &|_| false);
            (tag_in_name == Case::Pascal.convert(&tag)).then(|| self.compare_enum(ts_enum, json.variant_names(rs_enum)))
        })
    }

    /// For a field with a shared type, only the place of the shared type is checked.
    fn compare_struct(&self, interface: &TSInterfaceDeclaration<'static>, item: &'static ItemStruct, json: &JsonToTs) -> Vec<TypeDifference> {
        let shared_names = self.shared_names();
        let mut ts_fields = self.ts.interface_fields(interface);
        let mut differences = Vec::new();
        for (field_name, field) in json.fields(item) {
            let Some(property) = ts_fields.remove(field_name.as_str()) else {
                let (line, column) = self.ts.position(interface.span.start);
                differences.push(TypeDifference {
                    line,
                    column,
                    kind: DifferenceKind::OnlyInBackend(field_name),
                });
                continue;
            };
            let start = property.span.start;
            for custom in Node::names_of_type(&field.ty) {
                if self.is_shared(custom) == Some(true) && !shared_names.iter().any(|shared| *custom == *shared) {
                    let kind = DifferenceKind::NoSharedType {
                        field: field_name.clone(),
                        name: custom,
                    };
                    let (line, column) = self.ts.position(start);
                    differences.push(TypeDifference { line, column, kind });
                }
            }
            let expected = json.field_type(field);
            let (Some(expected), Some(annotation)) = (expected, &property.type_annotation) else { continue };
            let mut actual = self.ts.text(&annotation.type_annotation).to_owned();
            if property.optional {
                actual.push_str(" | undefined");
            }
            // The formatter can write a long type on more than one line.
            if !actual.split_whitespace().eq(expected.split_whitespace()) {
                let kind = DifferenceKind::FieldType { field: field_name, actual, expected };
                let (line, column) = self.ts.position(start);
                differences.push(TypeDifference { line, column, kind });
            }
        }
        if let Some(tag) = self.serde_tag_fields.get(&item.ident)
            && ts_fields.remove(tag.as_str()).is_none()
        {
            let (line, column) = self.ts.position(interface.span.start);
            differences.push(TypeDifference {
                line,
                column,
                kind: DifferenceKind::OnlyInBackend(tag.clone()),
            });
        }
        for (field_name, property) in ts_fields {
            let (line, column) = self.ts.position(property.span.start);
            differences.push(TypeDifference {
                line,
                column,
                kind: DifferenceKind::OnlyInFrontend(field_name),
            });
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
                let (line, column) = self.ts.position(ts_enum.span.start);
                differences.push(TypeDifference {
                    line,
                    column,
                    kind: DifferenceKind::OnlyInBackend(value),
                });
            }
        }
        for (value, start) in ts_values {
            let (line, column) = self.ts.position(start);
            differences.push(TypeDifference {
                line,
                column,
                kind: DifferenceKind::OnlyInFrontend(value),
            });
        }
        differences
    }

    /// The names that `shared-type.ts` declares, or the names that a different file imports from it.
    fn shared_names(&self) -> Vec<&str> {
        if self.ts_path == Path::new(SHARED_TYPE_FILE) {
            let names = self.ts.declarations().filter_map(|(_, declaration)| declaration.id());
            return names.map(|id| id.name.as_str()).collect();
        }
        let shared_type = Path::new(SHARED_TYPE_FILE).with_extension("");
        let paths = self.ts.imports().map(|(_, path)| path);
        let shared = paths.filter(|path| self.ts_path.import_target(path).is_some_and(|target| target.with_extension("") == shared_type));
        shared.flat_map(|path| self.ts.named_imports(path)).map(|(imported, _)| imported).collect()
    }

    /// If the place of a custom type is `shared-type.ts`. A type of the backend file itself and a type of a view are not
    /// shared, but each type that `shared-type.ts` uses is. `None` for a type that is not from the crate, such as `String`.
    ///
    /// `plain-serde-type` makes sure that a type from the crate is a struct or an enum.
    fn is_shared(&self, name: &Ident) -> Option<bool> {
        let is_local = self.rs.find_type(name).is_some();
        let paths = self.rs.imported_paths(name);
        if !is_local && paths.is_empty() {
            return None;
        }
        let is_view = paths.iter().any(|path| path.starts_with("src/view"));
        Some(self.ts_path == Path::new(SHARED_TYPE_FILE) || !(is_local || is_view))
    }
}
