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

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::exports;

    use crate::file::ts::TsFile;

    fn names(source: &str) -> Vec<Option<&'static str>> {
        exports(TsFile::parse(Path::new("a.ts"), source).unwrap().semantic.nodes().program())
    }

    #[test]
    fn a_class_and_a_function_have_a_name() {
        assert_eq!(names("export class A {}\nexport function b() {}\nfunction c() {}\n"), [Some("A"), Some("b")]);
        assert_eq!(names("export default class A {}"), [Some("A")]);
        assert_eq!(names("export default function () {}"), [None]);
    }

    #[test]
    fn the_overloads_of_a_function_are_one_export() {
        assert_eq!(
            names("export function a(b: string): void;\nexport function a(b: number): void;\nexport function a(): void {}\n"),
            [Some("a")]
        );
    }

    #[test]
    fn a_different_value_has_no_name() {
        assert_eq!(names("export const a = 1, b = 2;\nexport enum C {}\nexport default 1;\n"), [None; 4]);
        assert_eq!(names("const a = 1;\nexport {a, type B};\nexport {c} from \"c\";\n"), [None; 2]);
        assert_eq!(names("export * from \"a\";"), [None; 2]);
    }

    #[test]
    fn a_type_is_not_an_export() {
        let source = "export type A = 1;\nexport interface B {}\nexport type {C} from \"c\";\nexport type * from \"d\";\nexport default interface E {}\n";
        assert!(names(source).is_empty());
    }
}
