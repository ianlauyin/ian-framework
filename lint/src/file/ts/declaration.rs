use oxc_ast::ast::{
    BindingPattern, Class, Declaration, Expression, Function, ImportDeclarationSpecifier,
    ModuleExportName, Program, Statement, TSType, TSTypeAnnotation, TSTypeName,
    VariableDeclaration, VariableDeclarationKind,
};

pub(crate) enum Constant<'a> {
    Absent,
    Untyped(u32),
    Typed(u32, &'a str),
}

pub(crate) fn imports<'a>(program: &'a Program<'_>, specifier: &str) -> Vec<(&'a str, &'a str)> {
    let mut names = Vec::new();
    for statement in &program.body {
        let Statement::ImportDeclaration(import) = statement else {
            continue;
        };
        if import.source.value.as_str() != Some(specifier) {
            continue;
        }
        for item in import.specifiers.iter().flatten() {
            let ImportDeclarationSpecifier::ImportSpecifier(item) = item else {
                continue;
            };
            let imported = match &item.imported {
                ModuleExportName::IdentifierName(name) => name.name.as_str(),
                ModuleExportName::IdentifierReference(name) => name.name.as_str(),
                ModuleExportName::StringLiteral(name) => name.value.as_str().unwrap_or(""),
            };
            names.push((imported, item.local.name.as_str()));
        }
    }
    names
}

pub(crate) fn constant<'a>(program: &'a Program<'_>, name: &str) -> Constant<'a> {
    for statement in &program.body {
        let found = match statement {
            Statement::VariableDeclaration(variable) => constant_in(variable, name),
            Statement::FunctionDeclaration(function) => function_in(function, name),
            Statement::ExportDeclaration(export) => match &export.declaration {
                Declaration::VariableDeclaration(variable) => constant_in(variable, name),
                Declaration::FunctionDeclaration(function) => function_in(function, name),
                _ => None,
            },
            _ => None,
        };
        if let Some(found) = found {
            return found;
        }
    }
    Constant::Absent
}

pub(crate) fn extends(class: &Class<'_>, base: &str) -> bool {
    match class
        .heritage
        .as_ref()
        .map(|heritage| heritage.expression.without_parentheses())
    {
        Some(Expression::Identifier(name)) => name.name.as_str() == base,
        _ => false,
    }
}

fn constant_in<'a>(variable: &'a VariableDeclaration<'_>, name: &str) -> Option<Constant<'a>> {
    if variable.kind != VariableDeclarationKind::Const {
        return None;
    }
    let declarator = variable.declarations.iter().find(|declarator| {
        matches!(&declarator.id, BindingPattern::BindingIdentifier(id) if id.name.as_str() == name)
    })?;
    Some(typed(
        declarator.span.start,
        declarator.type_annotation.as_deref(),
    ))
}

fn function_in<'a>(function: &'a Function<'_>, name: &str) -> Option<Constant<'a>> {
    if function.id.as_ref()?.name.as_str() != name {
        return None;
    }
    Some(typed(function.span.start, function.return_type.as_deref()))
}

fn typed<'a>(offset: u32, annotation: Option<&'a TSTypeAnnotation<'_>>) -> Constant<'a> {
    match annotation.and_then(type_name) {
        Some(name) => Constant::Typed(offset, name),
        None => Constant::Untyped(offset),
    }
}

fn type_name<'a>(annotation: &'a TSTypeAnnotation<'_>) -> Option<&'a str> {
    let TSType::TSTypeReference(reference) = &annotation.type_annotation else {
        return None;
    };
    let TSTypeName::IdentifierReference(name) = &reference.type_name else {
        return None;
    };
    Some(name.name.as_str())
}
