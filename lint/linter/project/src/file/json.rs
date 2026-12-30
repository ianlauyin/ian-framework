//! The JSON between the backend and the frontend: the names that serde gives, and the TypeScript types.

use syn::Attribute;
use syn::Field;
use syn::Fields;
use syn::GenericArgument;
use syn::Ident;
use syn::ItemEnum;
use syn::ItemStruct;
use syn::PathArguments;
use syn::PathSegment;
use syn::Type;
use syn::ext::IdentExt as _;

use ian_lint_core::file::case::Case;

use crate::file::rs::serde::Direction;
use crate::file::rs::serde::SerdeAttrs;

/// Changes the JSON of one backend type to TypeScript.
pub(crate) struct JsonToTs<'a> {
    direction: Direction,
    /// The `rename_all` of the type.
    case: String,
    /// If a type has the same name in TypeScript.
    is_custom: &'a dyn Fn(&Ident) -> bool,
}

impl<'a> JsonToTs<'a> {
    /// `attrs` are the attributes of the struct or the enum.
    pub(crate) fn new(attrs: &[Attribute], is_custom: &'a dyn Fn(&Ident) -> bool) -> Self {
        let direction = Direction::of_type(attrs);
        let case = SerdeAttrs::new(attrs).text("rename_all", direction).unwrap_or_default();
        Self { direction, case, is_custom }
    }

    /// The fields of the struct, with their keys.
    pub(crate) fn fields<'b>(&self, item: &'b ItemStruct) -> impl Iterator<Item = (String, &'b Field)> {
        item.fields.iter().filter_map(|field| Some((self.name(&field.attrs, field.ident.as_ref()?), field)))
    }

    /// The values of the enum. `None` for an enum with data, because its JSON is an object.
    pub(crate) fn enum_values(&self, item: &ItemEnum) -> Option<Vec<String>> {
        let is_unit = item.variants.iter().all(|variant| matches!(variant.fields, Fields::Unit));
        is_unit.then(|| self.variant_names(item))
    }

    /// The names of the variants. For an enum with a tag, they are the values of the tag.
    pub(crate) fn variant_names(&self, item: &ItemEnum) -> Vec<String> {
        item.variants.iter().map(|variant| self.name(&variant.attrs, &variant.ident)).collect()
    }

    /// The type of a field: `(number | null)[]` for `Vec<Option<u8>>`. `None` for a type that is not known.
    pub(crate) fn field_type(&self, field: &Field) -> Option<String> {
        if SerdeAttrs::new(&field.attrs).has(&["with", "serialize_with", "deserialize_with"]) {
            return None;
        }
        self.ts_type(&field.ty)
    }

    /// The name of a field or a variant.
    fn name(&self, attrs: &[Attribute], ident: &Ident) -> String {
        let rename = SerdeAttrs::new(attrs).text("rename", self.direction);
        rename.unwrap_or_else(|| apply_rename_all(&ident.unraw().to_string(), &self.case))
    }

    /// The TypeScript type of the JSON of `ty`. `None` for a type that is not known.
    pub(crate) fn ts_type(&self, ty: &Type) -> Option<String> {
        if matches!(ty, Type::Tuple(tuple) if tuple.elems.is_empty()) {
            return Some("null".to_owned());
        }
        let Type::Path(path) = ty else { return None };
        let segment = path.path.segments.last()?;
        let argument = || self.ts_type(first_argument(segment)?);
        match segment.ident.to_string().as_str() {
            "String" | "Uuid" | "DateTime" | "NaiveDate" => Some("string".to_owned()),
            "bool" => Some("boolean".to_owned()),
            "u8" | "u16" | "u32" | "u64" | "usize" | "i8" | "i16" | "i32" | "i64" | "isize" | "f32" | "f64" => Some("number".to_owned()),
            "Box" => argument(),
            "Option" => Some(format!("{} | null", argument()?)),
            "Vec" => {
                let inner = argument()?;
                Some(if inner.contains('|') { format!("({inner})[]") } else { format!("{inner}[]") })
            }
            name => ((self.is_custom)(&segment.ident) && first_argument(segment).is_none()).then(|| name.to_owned()),
        }
    }
}

/// `Item` for `Json<Item>`, and for `Result<Item, Exception>`.
pub(crate) fn first_argument(segment: &PathSegment) -> Option<&Type> {
    let PathArguments::AngleBracketed(arguments) = &segment.arguments else { return None };
    arguments.args.iter().find_map(|argument| if let GenericArgument::Type(inner) = argument { Some(inner) } else { None })
}

/// The name with `rename_all = "{case}"`. An acronym is one word, but for serde each of its letters is a word.
fn apply_rename_all(name: &str, case: &str) -> String {
    match case {
        "lowercase" => name.to_ascii_lowercase(),
        "UPPERCASE" => name.to_ascii_uppercase(),
        "PascalCase" => Case::Pascal.convert(name),
        "camelCase" => Case::Camel.convert(name),
        "snake_case" => Case::Snake.convert(name),
        "SCREAMING_SNAKE_CASE" => Case::AllUpper.convert(name),
        "kebab-case" => Case::Kebab.convert(name),
        "SCREAMING-KEBAB-CASE" => Case::AllUpper.convert(name).replace('_', "-"),
        _ => name.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use syn::ItemStruct;

    use super::JsonToTs;
    use super::apply_rename_all;

    #[test]
    fn the_keys_of_a_type_with_only_deserialize_are_those_that_serde_reads() {
        let fields = "{ #[serde(rename(serialize = \"out\", deserialize = \"in\"))] a: u8 }";
        let names = |derive: &str| {
            let item: ItemStruct = syn::parse_str(&format!("#[derive({derive})] struct A {fields}")).unwrap();
            JsonToTs::new(&item.attrs, &|_| false).fields(&item).map(|(name, _)| name).collect::<Vec<_>>()
        };
        assert_eq!(names("Serialize"), ["out"]);
        assert_eq!(names("Serialize, Deserialize"), ["out"]);
        assert_eq!(names("Deserialize"), ["in"]);
    }

    #[test]
    fn a_name_has_the_case_that_serde_gives() {
        let cases = [
            "lowercase",
            "UPPERCASE",
            "PascalCase",
            "camelCase",
            "snake_case",
            "SCREAMING_SNAKE_CASE",
            "kebab-case",
            "SCREAMING-KEBAB-CASE",
        ];
        assert_eq!(
            cases.map(|case| apply_rename_all("paid_up", case)),
            ["paid_up", "PAID_UP", "PaidUp", "paidUp", "paid_up", "PAID_UP", "paid-up", "PAID-UP"]
        );
        assert_eq!(
            cases.map(|case| apply_rename_all("PaidUp", case)),
            ["paidup", "PAIDUP", "PaidUp", "paidUp", "paid_up", "PAID_UP", "paid-up", "PAID-UP"]
        );
    }

    #[test]
    fn field_type_is_the_type_of_the_json() {
        let source = "struct A { a: Vec<Option<f64>>, b: Option<Box<Known>>, c: Other, d: HashMap<String, u8>, #[serde(with = \"x\")] e: u8, f: Vec<bool>, g: Uuid, h: (), i: Known<u8> }";
        let item: ItemStruct = syn::parse_str(source).unwrap();
        let json = JsonToTs::new(&item.attrs, &|name| name == "Known");
        let types: Vec<_> = item.fields.iter().map(|field| json.field_type(field).unwrap_or_default()).collect();
        assert_eq!(types, ["(number | null)[]", "Known | null", "", "", "", "boolean[]", "string", "null", ""]);
    }
}
