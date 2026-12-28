use oxc_ast::ast::ClassElement;
use oxc_ast::ast::Expression;
use oxc_ast::ast::PropertyKey;
use oxc_ast::ast::TSAccessibility;

pub trait ClassElementExt {
    /// `private a` or `#a`.
    fn is_private(&self) -> bool;
}

impl ClassElementExt for ClassElement<'_> {
    fn is_private(&self) -> bool {
        self.accessibility().is_some_and(TSAccessibility::is_private) || matches!(self.property_key(), Some(PropertyKey::PrivateIdentifier(_)))
    }
}

pub trait ExpressionExt {
    /// A function expression or an arrow function, also in parentheses or in a type cast: `(() => {}) as A`.
    ///
    /// `Expression::is_function` of oxc does not look into parentheses or a type cast.
    fn is_function_value(&self) -> bool;
}

impl ExpressionExt for Expression<'_> {
    fn is_function_value(&self) -> bool {
        matches!(self.get_inner_expression(), Self::FunctionExpression(_) | Self::ArrowFunctionExpression(_))
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::ClassElementExt;
    use super::ExpressionExt as _;

    use crate::file::ts::TsFile;

    #[test]
    fn private_member_has_the_keyword_or_the_hash() {
        let file = TsFile::parse(Path::new("a.ts"), "class A { a() {} private b() {} #c = 1; public d = 2; static {} }").unwrap();
        let body = file.class_bodies().next();
        let private: Vec<bool> = body.unwrap().body.iter().map(ClassElementExt::is_private).collect();
        assert_eq!(private, [false, true, true, false, false]);
    }

    #[test]
    fn function_value_is_found_in_parentheses_and_in_a_type_cast() {
        let source = "const a = () => {}, b = function () {}, c = (() => {}), d = (() => {}) as E, f = (() => {}) satisfies G, h = i(() => {}), j = 1;";
        let file = TsFile::parse(Path::new("a.ts"), source).unwrap();
        let functions: Vec<bool> = file.consts().map(|constant| constant.value.is_function_value()).collect();
        assert_eq!(functions, [true, true, true, true, true, false, false]);
    }
}
