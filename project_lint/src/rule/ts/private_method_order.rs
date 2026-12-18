// The private method `{name}` is before a method that is not private.
// Move the private methods below all the other methods of the class.
// Why a lint rule: That order keeps the public methods of a class in one place.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::in_tests;
use crate::file::ts::ParsedTypeScriptFile;
use crate::file::ts::kind::TsNodeKind;
use crate::file::ts::node::NodeIndex;
use crate::file::ts::node::TsNode;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "private-method-order",
    reason: Some("That order keeps the public methods of a class in one place."),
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
        let Some(last) = methods.iter().rposition(|method| !matches!(method.kind, TsNodeKind::ClassMethod { is_private: true, .. })) else {
            continue;
        };
        for method in methods.iter().take(last) {
            let TsNodeKind::ClassMethod {
                name, hash_name, is_private: true, ..
            } = &method.kind
            else {
                continue;
            };
            diagnostics.push(Diagnostic::ian_project_lint(
                path,
                method.line,
                method.column,
                RULE,
                format!("The private method {} is before a method that is not private.", method_name(hash_name.as_deref(), name)),
                "Move the private methods below all the other methods of the class.",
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
    fn private_methods_last_passes() {
        let source = "\
class A {
    private count = 1;
    constructor() {}
    load() {}
    protected save() {}
    static make() {}
    private helper() {}
    #other() {}
}
class B {
    private helper() {}
}
";
        assert!(diagnostics(source).is_empty());
    }

    #[test]
    fn a_private_method_before_a_method_fails() {
        let source = "\
export class A {
    private helper() {}
    load() {}
    #other() {}
    get value() { return 1; }
    private last() {}
}
class B {
    run() {
        return class {
            private inner() {}
            outer() {}
        };
    }
}
";
        let found = diagnostics(source);
        assert_eq!(found.len(), 3);
        assert_eq!(found[0].line, 2);
        assert_eq!(found[0].rule.id, "private-method-order");
        assert_eq!(found[0].problem, "The private method `helper` is before a method that is not private.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Move the private methods below all the other methods of the class.");
        assert_eq!(found[1].line, 4);
        assert_eq!(found[1].problem, "The private method `#other` is before a method that is not private.");
        assert_eq!(found[2].line, 11);
    }
}
