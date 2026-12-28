use syn::Attribute;
use syn::Path;
use syn::Token;
use syn::punctuated::Punctuated;

/// If the type has `#[derive(Serialize)]` or `#[derive(serde::Serialize)]`, for the trait `Serialize`.
pub fn derives(attrs: &[Attribute], name: &str) -> bool {
    attrs
        .iter()
        .filter(|attr| attr.path().is_ident("derive"))
        .filter_map(|attr| attr.parse_args_with(Punctuated::<Path, Token![,]>::parse_terminated).ok())
        .flatten()
        .any(|path| path.segments.last().is_some_and(|segment| segment.ident == name))
}

#[cfg(test)]
mod tests {
    use syn::ItemStruct;

    use super::derives;

    fn item(attribute: &str) -> ItemStruct {
        syn::parse_str(&format!("{attribute} struct A;")).unwrap()
    }

    #[test]
    fn derives_reads_each_derive() {
        assert!(derives(&item("#[derive(Debug)] #[derive(Clone, serde::Serialize)]").attrs, "Serialize"));
        assert!(!derives(&item("#[derive(Debug, Deserialize)]").attrs, "Serialize"));
    }
}
