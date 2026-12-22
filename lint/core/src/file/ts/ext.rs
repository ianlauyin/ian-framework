//! Methods on the types of oxc and of `std` that the rules use.

use oxc_ast::ast::{ClassElement, JSXAttribute, JSXAttributeItem, JSXOpeningElement, PropertyKey, TSAccessibility};

pub trait JsxOpeningElementExt<'a> {
    /// The attribute `name` of the tag. A spread is not read.
    fn attribute(&self, name: &str) -> Option<&JSXAttribute<'a>>;
}

impl<'a> JsxOpeningElementExt<'a> for JSXOpeningElement<'a> {
    fn attribute(&self, name: &str) -> Option<&JSXAttribute<'a>> {
        self.attributes.iter().filter_map(JSXAttributeItem::as_attribute).find(|attribute| attribute.is_identifier(name))
    }
}

pub trait ClassElementExt {
    /// `private a` or `#a`.
    fn is_private(&self) -> bool;
}

impl ClassElementExt for ClassElement<'_> {
    fn is_private(&self) -> bool {
        self.accessibility().is_some_and(TSAccessibility::is_private) || matches!(self.property_key(), Some(PropertyKey::PrivateIdentifier(_)))
    }
}

pub trait StrExt {
    /// `useMain`, but not `user` or `use`.
    fn is_hook_name(&self) -> bool;
}

impl StrExt for str {
    fn is_hook_name(&self) -> bool {
        self.strip_prefix("use").is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_uppercase()))
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use oxc_ast::AstKind;

    use super::{ClassElementExt, JsxOpeningElementExt as _, StrExt};
    use crate::file::ts::TsFile;

    #[test]
    fn attribute_is_found_by_its_name() {
        let file = TsFile::parse(Path::new("a.tsx"), "const a = <div {...b} class=\"c\" />;").unwrap();
        let tag = file
            .semantic
            .nodes()
            .iter()
            .find_map(|node| if let AstKind::JSXOpeningElement(tag) = node.kind() { Some(tag) } else { None });
        let tag = tag.unwrap();
        assert!(tag.attribute("class").is_some());
        assert!(tag.attribute("id").is_none());
    }

    #[test]
    fn private_member_has_the_keyword_or_the_hash() {
        let file = TsFile::parse(Path::new("a.ts"), "class A { a() {} private b() {} #c = 1; public d = 2; static {} }").unwrap();
        let body = file.semantic.nodes().iter().find_map(|node| if let AstKind::ClassBody(body) = node.kind() { Some(body) } else { None });
        let private: Vec<bool> = body.unwrap().body.iter().map(ClassElementExt::is_private).collect();
        assert_eq!(private, [false, true, true, false, false]);
    }

    #[test]
    fn hook_name_has_an_upper_case_letter_after_use() {
        assert_eq!(
            ["useMain", "useA", "use", "user", "UseMain", "main"].map(StrExt::is_hook_name),
            [true, true, false, false, false, false]
        );
    }
}
