use oxc_ast::ast::BindingIdentifier;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::ExportDefaultDeclarationKind;
use oxc_ast::ast::ExportSpecifier;
use oxc_ast::ast::ImportOrExportKind;
use oxc_ast::ast::Program;
use oxc_ast::ast::Statement;

/// The name of an exported class or function. `None` for a different export.
pub(super) type Export = Option<&'static str>;

/// The exports of the file that are not types.
#[expect(clippy::wildcard_enum_match_arm, reason = "Only a few of the many syntax variants are an export with a name.")]
pub(super) fn exports(program: &Program<'static>) -> Vec<Export> {
    let mut exports = Vec::new();
    for statement in &program.body {
        match statement {
            // `export *` can be more than one export.
            Statement::ExportAllDeclaration(export) if export.export_kind != ImportOrExportKind::Type => exports.extend([None, None]),
            Statement::ExportDeclaration(export) => match &export.declaration {
                Declaration::ClassDeclaration(class) => exports.push(name(class.id.as_ref())),
                Declaration::FunctionDeclaration(function) => exports.push(name(function.id.as_ref())),
                Declaration::VariableDeclaration(variables) => exports.extend(variables.declarations.iter().map(|_| None)),
                Declaration::TSEnumDeclaration(_) => exports.push(None),
                _ => {}
            },
            Statement::ExportDefaultDeclaration(export) => match &export.declaration {
                ExportDefaultDeclarationKind::ClassDeclaration(class) => exports.push(name(class.id.as_ref())),
                ExportDefaultDeclarationKind::FunctionDeclaration(function) => exports.push(name(function.id.as_ref())),
                ExportDefaultDeclarationKind::TSInterfaceDeclaration(_) => {}
                _ => exports.push(None),
            },
            Statement::ExportNamedDeclaration(export) if export.export_kind != ImportOrExportKind::Type => exports.extend(values(&export.specifiers)),
            Statement::ExportFromDeclaration(export) if export.export_kind != ImportOrExportKind::Type => exports.extend(values(&export.specifiers)),
            _ => {}
        }
    }
    // The overloads of a function are one export.
    exports.dedup_by(|a, b| a == b && a.is_some());
    exports
}

fn name(id: Option<&BindingIdentifier<'static>>) -> Export {
    id.map(|id| id.name.as_str())
}

/// `a` of `export {a, type B}`.
fn values(specifiers: &[ExportSpecifier]) -> impl Iterator<Item = Export> {
    specifiers.iter().filter(|specifier| specifier.export_kind != ImportOrExportKind::Type).map(|_| None)
}
