use std::path::Path;

use oxc_ast::AstKind;
use oxc_ast::ast::ClassElement;
use oxc_ast::ast::Expression;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-arrow-method",
    reason: Some("An arrow function property is an instance field. It is not on the prototype, so a subclass cannot override it and call `super`."),
};

const BASES: [&str; 2] = ["PageContext", "Module"];

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if path.starts_with("test") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for node in file.semantic.nodes().iter() {
        let AstKind::Class(class) = node.kind() else { continue };
        // The base class is a plain name.
        let base = class.heritage.as_ref().map(|heritage| heritage.expression.without_parentheses());
        if !matches!(base, Some(Expression::Identifier(base)) if BASES.contains(&base.name.as_str())) {
            continue;
        }
        for member in &class.body.body {
            let ClassElement::PropertyDefinition(property) = member else { continue };
            let value = property.value.as_ref().map(Expression::without_parentheses);
            if !matches!(value, Some(Expression::ArrowFunctionExpression(_))) {
                continue;
            }
            let name = file.property_name(&property.key).unwrap_or_default();
            let name = if name.is_empty() { "A method".to_owned() } else { format!("`{name}`") };
            let (line, column) = file.position(property.span.start);
            diagnostics.push(Diagnostic::ian_lint(
                path,
                line,
                column,
                RULE,
                format!("{name} is an arrow function."),
                "Write the method as a class method.",
            ));
        }
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use ian_lint_core::diagnostic::Diagnostic;

    use super::diagnose;

    use crate::ts::tests::with_source;

    fn diagnostics(source: &str) -> Vec<Diagnostic> {
        with_source(Path::new("src/a.ts"), source, diagnose)
    }

    #[test]
    fn a_class_method_passes() {
        let source = "\
class A extends PageContext<State> {
    load() {}
    count = 1;
    helper = function () {};
}
class B {
    run = () => {};
}
class C extends Other {
    run = () => {};
}
";
        assert!(diagnostics(source).is_empty());
    }

    #[test]
    fn an_arrow_method_fails() {
        let source = "\
export class A extends PageContext<State> {
    load = () => {};
}
export abstract class B extends Module<State> {
    run = async () => {};
}
";
        let found = diagnostics(source);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].line, 2);
        assert_eq!(found[0].rule.id, "no-arrow-method");
        assert_eq!(found[0].problem, "`load` is an arrow function.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Write the method as a class method.");
        assert_eq!(found[1].line, 5);
        assert_eq!(found[1].problem, "`run` is an arrow function.");
    }
}
