// A method of a class that extends `PageContext` or `Module` is an arrow function.
// Write the method as a class method.
// Why a lint rule: An arrow function property is an instance field. It is not on the prototype, so a subclass cannot override it and call `super`.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::in_tests;
use crate::file::ts::TsFile;
use crate::file::ts::function::Function;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::Node;
use crate::file::ts::node::NodeIndex;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-arrow-method",
    reason: Some("An arrow function property is an instance field. It is not on the prototype, so a subclass cannot override it and call `super`."),
};

const BASES: [&str; 2] = ["PageContext", "Module"];

pub fn diagnose(path: &Path, file: &TsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if in_tests(path, srcs) {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for (class, node) in file.nodes.iter().enumerate() {
        if !matches!(&node.kind, Kind::Class { extends: Some(base), .. } if BASES.contains(&base.as_str())) {
            continue;
        }
        for member in members(file, class) {
            let Kind::ClassProperty { name, value: Some(value), .. } = &member.kind else {
                continue;
            };
            if !function(file, *value).is_some_and(|function| function.is_arrow) {
                continue;
            }
            let name = if name.is_empty() { "A method".to_owned() } else { format!("`{name}`") };
            diagnostics.push(Diagnostic::ian_lint(
                path,
                member.line,
                member.column,
                RULE,
                format!("{name} is an arrow function."),
                "Write the method as a class method.",
            ));
        }
    }
    diagnostics
}

/// The nodes directly in the node at `index`, in the order of the source.
fn children(file: &TsFile, index: NodeIndex) -> impl Iterator<Item = (NodeIndex, &Node)> {
    let descendants = file.nodes.iter().enumerate().skip(index + 1).take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}

/// The members of the class at `class`.
fn members(file: &TsFile, class: NodeIndex) -> impl Iterator<Item = &Node> {
    let bodies = children(file, class).filter(|(_, node)| matches!(node.kind, Kind::ClassBody));
    bodies.flat_map(move |(body, _)| children(file, body)).map(|(_, member)| member)
}

/// The expression at `index`, without the parentheses around it.
fn without_parentheses(file: &TsFile, mut index: NodeIndex) -> NodeIndex {
    while let Kind::Parenthesized { inner } = *file.kind(index) {
        index = inner;
    }
    index
}

/// The function that is the value of the expression at `index`. Parentheses around it are ignored.
fn function(file: &TsFile, index: NodeIndex) -> Option<&Function> {
    let Kind::Function(function) = file.kind(without_parentheses(file, index)) else {
        return None;
    };
    Some(function)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::Diagnostic;
    use crate::rule::shared::ts::tests::with_source;
    use std::path::Path;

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
