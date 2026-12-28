use std::path::Path;

use oxc_ast::AstKind;
use oxc_ast::ast::TSType;
use oxc_ast::ast::TSTypeName;
use oxc_span::GetSpan as _;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "component-props",
    reason: Some("Each component has the same name for its props type. An exported props type before the component lets a caller read the props first and import them."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src/component") {
        return Vec::new();
    }

    let mut diagnostics = Vec::new();
    // The position of the first `Props` in the parameter of a component.
    let mut first_usage = None;
    for component in file.exported_components() {
        let Some(annotation) = component.params.items.first().and_then(|parameter| parameter.type_annotation.as_ref()) else {
            continue;
        };
        let props_type = &annotation.type_annotation;
        let start = props_type.span().start;
        let type_name = plain_name(props_type);
        if type_name == Some("Props") {
            first_usage.get_or_insert(start);
            continue;
        }
        let (line, column) = file.position(start);
        if let Some(name) = type_name {
            let problem = format!("The props type `{name}` does not have the name `Props`.");
            let fix = "Name the props type `Props`.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        } else {
            let problem = "The props type does not have the name `Props`.";
            let fix = "Name the props type `Props`, and declare it as an interface.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    }

    // The components of a file share one `Props`, so its declaration is checked one time.
    let Some(first_usage) = first_usage else { return diagnostics };
    let symbol = file.semantic.scoping().get_root_binding("Props".into());
    let declaration = symbol
        .map(|symbol| file.semantic.symbol_declaration(symbol))
        .filter(|node| matches!(node.kind(), AstKind::TSInterfaceDeclaration(_) | AstKind::TSTypeAliasDeclaration(_)));
    let Some(declaration) = declaration else {
        let (line, column) = file.position(first_usage);
        let problem = "The file does not declare the props type `Props`.";
        let fix = "Declare `export interface Props` in this file, before the component.";
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        return diagnostics;
    };

    let is_interface = matches!(declaration.kind(), AstKind::TSInterfaceDeclaration(_));
    let parent = file.semantic.nodes().parent_kind(declaration.id());
    let is_exported = matches!(parent, AstKind::ExportDeclaration(_));
    // The position of an exported type is the position of its `export`.
    let start = if is_exported { parent.span().start } else { declaration.kind().span().start };
    let (line, column) = file.position(start);

    if !is_interface {
        let problem = "The props type `Props` is not an interface.";
        let fix = "Declare the props type as an interface.";
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    if !is_exported {
        let problem = "The props type `Props` is not exported.";
        let fix = "Export the props type.";
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    if start > first_usage {
        let problem = "The props type `Props` is after the component.";
        let fix = "Declare the props type before the component.";
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}

/// `Type` of `Type` and `Type<T>`. `None` for each other type, such as `A.Type` and `{a: string}`.
fn plain_name(ts_type: &TSType<'static>) -> Option<&'static str> {
    let TSType::TSTypeReference(reference) = ts_type else { return None };
    let TSTypeName::IdentifierReference(name) = &reference.type_name else { return None };
    Some(name.name.as_str())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use oxc_ast::ast::Declaration;

    use ian_lint_core::file::ts::TsFile;

    use super::plain_name;

    #[test]
    fn plain_name_is_only_of_a_type_with_one_name() {
        let file = TsFile::parse(Path::new("a.ts"), "type A = B;\ntype C = D<E>;\ntype F = G.H;\ntype I = {j: string};").unwrap();
        let names: Vec<_> = file
            .declarations()
            .map(|(_, declaration)| {
                if let Declaration::TSTypeAliasDeclaration(alias) = declaration {
                    plain_name(&alias.type_annotation)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(names, [Some("B"), Some("D"), None, None]);
    }
}
