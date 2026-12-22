use std::path::Path;

use oxc_ast::AstKind;
use oxc_ast::ast::{ClassElement, PropertyKey};

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "override-method-order",
    reason: Some("That order keeps the constructor at the top of a class, and the methods that change the base class directly below it."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for node in file.semantic.nodes().iter() {
        let AstKind::ClassBody(body) = node.kind() else { continue };
        let methods = || {
            body.body
                .iter()
                .filter_map(|member| if let ClassElement::MethodDefinition(method) = member { Some(&**method) } else { None })
        };
        let constructor = methods().find(|method| method.kind.is_constructor()).map(|method| method.span.start);
        let mut has_other = false;
        for method in methods().filter(|method| !method.kind.is_constructor()) {
            if !method.r#override {
                has_other = true;
                continue;
            }
            let place = if constructor.is_some_and(|constructor| method.span.start < constructor) {
                "before the constructor"
            } else if has_other {
                "after a method that is not an override"
            } else {
                continue;
            };
            let name = if let PropertyKey::PrivateIdentifier(identifier) = &method.key {
                format!("`#{}`", identifier.name)
            } else if let Some(name) = file.property_name(&method.key) {
                format!("`{name}`")
            } else {
                "a method".to_owned()
            };
            let (line, column) = file.position(method.span.start);
            let problem = format!("The override method {name} is {place}.");
            let fix = "Move the override methods below the constructor and above the other methods of the class.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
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
    fn override_methods_between_the_constructor_and_the_other_methods_pass() {
        let source = "\
class A extends B {
    override count = 1;
    constructor() { super(); }
    override save() {}
    override get value() { return 1; }
    load() {}
    private helper() {}
}
class C extends B {
    override save() {}
    load() {}
}
";
        assert!(diagnostics(source).is_empty());
    }

    #[test]
    fn an_override_method_before_the_constructor_fails() {
        let source = "\
export class A extends B {
    override save() {}
    override get value() { return 1; }
    constructor() { super(); }
}
class C {
    run() {
        return class extends B {
            override inner() {}
            constructor() { super(); }
        };
    }
}
";
        let found = diagnostics(source);
        assert_eq!(found.len(), 3);
        assert_eq!(found[0].line, 2);
        assert_eq!(found[0].rule.id, "override-method-order");
        assert_eq!(found[0].problem, "The override method `save` is before the constructor.");
        assert_eq!(
            found[0].fix.as_deref().unwrap_or_default(),
            "Move the override methods below the constructor and above the other methods of the class."
        );
        assert_eq!(found[1].line, 3);
        assert_eq!(found[1].problem, "The override method `value` is before the constructor.");
        assert_eq!(found[2].line, 9);
    }

    #[test]
    fn an_override_method_after_another_method_fails() {
        let source = "\
class A extends B {
    load() {}
    constructor() { super(); }
    override save() {}
}
class C extends B {
    load() {}
    override save() {}
}
";
        let found = diagnostics(source);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].line, 4);
        assert_eq!(found[0].problem, "The override method `save` is after a method that is not an override.");
        assert_eq!(found[1].line, 8);
    }

    #[test]
    fn the_error_has_the_position_and_the_name_of_the_method() {
        let source = "\
class A extends B {
    load() {}
    override #write() {}
    override [key]() {}
}
";
        let found = diagnostics(source);
        let errors: Vec<_> = found.iter().map(|item| (item.line, item.column, item.problem.as_str())).collect();
        assert_eq!(
            errors,
            [
                (3, 5, "The override method `#write` is after a method that is not an override."),
                (4, 5, "The override method a method is after a method that is not an override."),
            ]
        );
    }

    #[test]
    fn a_file_outside_src_is_not_checked() {
        let source = "class A extends B {\n    load() {}\n    override save() {}\n}\n";
        assert_eq!(diagnostics(source).len(), 1);
        for path in ["tests/a.test.ts", "vite.config.ts"] {
            assert!(with_source(Path::new(path), source, diagnose).is_empty());
        }
    }
}
