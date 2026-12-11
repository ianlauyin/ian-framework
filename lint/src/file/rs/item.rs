use syn::Type;

pub(crate) fn type_name(ty: &Type) -> Option<String> {
    if let Type::Path(path) = ty {
        path.path.segments.last().map(|segment| segment.ident.to_string())
    } else if let Type::Group(group) = ty {
        type_name(&group.elem)
    } else if let Type::Paren(paren) = ty {
        type_name(&paren.elem)
    } else {
        None
    }
}
