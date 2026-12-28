use std::path::Path;

use oxc_ast::ast::Expression;
use oxc_ast::ast::ObjectMethodKind;
use oxc_ast::ast::ObjectPropertyKind;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::file::ts::constant::Const;
use ian_lint_core::file::ts::ext::ExpressionExt as _;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "function-in-object",
    reason: Some("One form for a group of functions: a class."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for Const { id, value, .. } in file.consts() {
        let Expression::ObjectExpression(object) = value.get_inner_expression() else { continue };
        if !object.properties.iter().any(is_function) {
            continue;
        }
        let name = id.name.as_str();
        let (line, column) = file.position(id.span.start);
        let problem = format!("`{name}` is an object with a function.");
        let fix = format!("Write `class {name}` with `static` members.");
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}

/// A method (`open() {}`) or a property with a function value (`open: () => {}`). A spread is not a function.
fn is_function(property: &ObjectPropertyKind) -> bool {
    match property {
        ObjectPropertyKind::ObjectProperty(property) => property.value.is_function_value(),
        ObjectPropertyKind::MethodProperty(method) => method.kind == ObjectMethodKind::Method,
        ObjectPropertyKind::SpreadProperty(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use oxc_ast::ast::Expression;

    use super::is_function;

    use ian_lint_core::file::ts::TsFile;

    #[test]
    fn a_method_and_a_function_value_are_functions() {
        let file = TsFile::parse(Path::new("a.ts"), "const a = {b() {}, c: () => {}, d: (function () {}), e: 1, get f() { return 1; }, ...g};").unwrap();
        let Expression::ObjectExpression(object) = file.consts().next().unwrap().value else {
            panic!("the value is an object")
        };
        assert_eq!(object.properties.iter().map(is_function).collect::<Vec<_>>(), [true, true, true, false, false, false]);
    }
}
