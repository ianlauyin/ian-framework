use std::path::Path;

use oxc_ast::ast::Statement;
use oxc_semantic::SymbolId;
use oxc_span::GetSpan as _;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "all-static-class-private-helper",
    reason: Some("A `private static` helper keeps the code of the class in one place, and other code cannot use it."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let nodes = file.semantic.nodes();
    let program = nodes.program();
    let Some((class, class_name)) = file.exported_static_classes().next() else {
        return Vec::new();
    };
    let mut diagnostics = Vec::new();
    for statement in &program.body {
        for (name, symbol) in helper_symbols(statement) {
            let mut references = file.semantic.symbol_references(symbol).map(|reference| nodes.kind(reference.node_id()).span()).peekable();
            let only_class_uses = references.peek().is_some() && references.all(|reference| class.span.contains_inclusive(reference) || statement.span().contains_inclusive(reference));
            if !only_class_uses {
                continue;
            }
            let (line, column) = file.position(statement.span().start);
            diagnostics.push(Diagnostic::ian_lint(
                path,
                line,
                column,
                RULE,
                format!("Only the class `{class_name}` uses the top-level helper `{name}`."),
                format!("Make it a `private static` member of `{class_name}`, and change each use to `{class_name}.{name}`."),
            ));
        }
    }
    diagnostics
}

/// The names that a top-level `function` or variable statement declares, when the statement is not exported, is not
/// `declare`, and has one declarator.
fn helper_symbols<'a>(statement: &Statement<'a>) -> Vec<(&'a str, SymbolId)> {
    let identifiers = if let Statement::FunctionDeclaration(function) = statement
        && !function.declare
    {
        function.id.iter().collect()
    } else if let Statement::VariableDeclaration(variables) = statement
        && !variables.declare
        && variables.declarations.len() == 1
        && let Some(declarator) = variables.declarations.first()
    {
        declarator.id.get_binding_identifiers()
    } else {
        Vec::new()
    };
    identifiers.into_iter().filter_map(|id| Some((id.name.as_str(), id.symbol_id.get()?))).collect()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::helper_symbols;

    use ian_lint_core::file::ts::TsFile;

    #[test]
    fn helper_symbols_are_the_names_of_a_statement_that_is_not_exported() {
        let names = |source: &str| -> Vec<&'static str> {
            let file = TsFile::parse(Path::new("a.ts"), source).unwrap();
            file.semantic.nodes().program().body.iter().flat_map(helper_symbols).map(|(name, _)| name).collect()
        };
        assert_eq!(names("function a() {}\nconst b = 1;\nconst {c, d} = e;"), ["a", "b", "c", "d"]);
        assert!(names("export function a() {}\ndeclare function b(): void;\ndeclare const c: number;\nconst d = 1, e = 2;").is_empty());
    }
}
