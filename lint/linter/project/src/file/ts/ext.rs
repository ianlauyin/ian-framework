use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Class;
use oxc_ast::ast::Expression;
use oxc_ast::ast::JSXAttribute;
use oxc_ast::ast::JSXAttributeItem;
use oxc_ast::ast::JSXOpeningElement;

pub(crate) trait JsxOpeningElementExt<'a> {
    /// The attribute `name` of the tag. A spread is not read.
    fn attribute(&self, name: &str) -> Option<&JSXAttribute<'a>>;
}

impl<'a> JsxOpeningElementExt<'a> for JSXOpeningElement<'a> {
    fn attribute(&self, name: &str) -> Option<&JSXAttribute<'a>> {
        self.attributes.iter().filter_map(JSXAttributeItem::as_attribute).find(|attribute| attribute.is_identifier(name))
    }
}

pub(crate) trait ClassExt {
    /// `B` of `class A extends B`. `None` when the base class is not a plain name.
    fn base_name(&self) -> Option<&'static str>;
}

impl ClassExt for Class<'static> {
    fn base_name(&self) -> Option<&'static str> {
        let Expression::Identifier(base) = self.heritage.as_ref()?.expression.without_parentheses() else {
            return None;
        };
        Some(base.name.as_str())
    }
}

pub(crate) trait CallExpressionExt<'a> {
    /// `a` of `a(b)`. `None` when the callee is not a plain name, such as `a.b(c)`.
    ///
    /// `CallExpression::callee_name` of oxc gives `b` for `a.b(c)`.
    fn plain_callee(&self) -> Option<&'a str>;
}

impl<'a> CallExpressionExt<'a> for CallExpression<'a> {
    fn plain_callee(&self) -> Option<&'a str> {
        let Expression::Identifier(callee) = &self.callee else { return None };
        Some(callee.name.as_str())
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use oxc_ast::AstKind;

    use ian_lint_core::file::ts::TsFile;

    use super::CallExpressionExt;
    use super::ClassExt;
    use super::JsxOpeningElementExt as _;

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
    fn base_name_is_only_of_a_base_class_with_a_plain_name() {
        let file = TsFile::parse(Path::new("a.ts"), "class A extends B<C> {}\nclass D extends (E) {}\nclass F extends G.H {}\nclass I {}").unwrap();
        let classes = file.semantic.nodes().iter().filter_map(|node| if let AstKind::Class(class) = node.kind() { Some(class) } else { None });
        assert_eq!(classes.map(ClassExt::base_name).collect::<Vec<_>>(), [Some("B"), Some("E"), None, None]);
    }

    #[test]
    fn plain_callee_is_only_a_plain_name() {
        let file = TsFile::parse(Path::new("a.ts"), "a(1);\nb.c(2);\n(d)(3);").unwrap();
        let calls = file
            .semantic
            .nodes()
            .iter()
            .filter_map(|node| if let AstKind::CallExpression(call) = node.kind() { Some(call) } else { None });
        assert_eq!(calls.map(CallExpressionExt::plain_callee).collect::<Vec<_>>(), [Some("a"), None, None]);
    }
}
