// The override method `{name}` is before the constructor, or after a method that is not an override.
// Move the override methods below the constructor and above the other methods of the class.
// Why a lint rule: That order keeps the constructor at the top of a class, and the methods that change the base class directly below it.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::in_tests;
use crate::file::ts::ParsedTypeScriptFile;
use crate::file::ts::kind::TsNodeKind;
use crate::file::ts::node::NodeIndex;
use crate::file::ts::node::TsNode;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "override-method-order",
    reason: Some("That order keeps the constructor at the top of a class, and the methods that change the base class directly below it."),
};

pub fn diagnose(path: &Path, file: &ParsedTypeScriptFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if in_tests(path, srcs) {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for (class, node) in file.nodes.iter().enumerate() {
        if !matches!(node.kind, TsNodeKind::Class { .. }) {
            continue;
        }
        let methods: Vec<_> = members(file, class).filter(|member| matches!(member.kind, TsNodeKind::ClassMethod { .. })).collect();
        let constructor = methods.iter().position(|method| matches!(method.kind, TsNodeKind::ClassMethod { is_constructor: true, .. }));
        let mut other = false;
        for (index, method) in methods.iter().enumerate() {
            let TsNodeKind::ClassMethod {
                name,
                hash_name,
                is_constructor: false,
                is_override,
                ..
            } = &method.kind
            else {
                continue;
            };
            if !is_override {
                other = true;
                continue;
            }
            let place = if constructor.is_some_and(|constructor| index < constructor) {
                "before the constructor"
            } else if other {
                "after a method that is not an override"
            } else {
                continue;
            };
            diagnostics.push(Diagnostic::ian_project_lint(
                path,
                method.line,
                method.column,
                RULE,
                format!("The override method {} is {place}.", method_name(hash_name.as_deref(), name)),
                "Move the override methods below the constructor and above the other methods of the class.",
            ));
        }
    }
    diagnostics
}

fn method_name(hash_name: Option<&str>, name: &str) -> String {
    match hash_name {
        Some(hash_name) => format!("`#{hash_name}`"),
        None if name.is_empty() => "a method".to_owned(),
        None => format!("`{name}`"),
    }
}

/// The nodes directly in the node at `index`, in the order of the source.
fn children(file: &ParsedTypeScriptFile, index: NodeIndex) -> impl Iterator<Item = (NodeIndex, &TsNode)> {
    let descendants = file.nodes.iter().enumerate().skip(index + 1).take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}

/// The members of the class at `class`.
fn members(file: &ParsedTypeScriptFile, class: NodeIndex) -> impl Iterator<Item = &TsNode> {
    let bodies = children(file, class).filter(|(_, node)| matches!(node.kind, TsNodeKind::ClassBody));
    bodies.flat_map(move |(body, _)| children(file, body)).map(|(_, member)| member)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::Diagnostic;
    use crate::rule::ts::tests::with_source;
    use std::path::Path;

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
}
