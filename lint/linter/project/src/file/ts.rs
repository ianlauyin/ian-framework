pub(crate) mod ext;

use std::collections::BTreeMap;

use oxc_ast::AstKind;
use oxc_ast::ast::Expression;
use oxc_ast::ast::IdentifierReference;
use oxc_ast::ast::ImportDeclarationSpecifier;
use oxc_ast::ast::StringLiteral;
use oxc_ast::ast::TSEnumMember;
use oxc_ast::ast::TSInterfaceDeclaration;
use oxc_ast::ast::TSPropertySignature;
use oxc_ast::ast::TSSignature;
use oxc_semantic::SymbolId;

use ian_lint_core::file::ts::TsFile;
use ian_lint_core::file::ts::constant::Const;

pub(crate) trait TsFileExt {
    /// Each `{x as y}` in the imports from `from`.
    ///
    /// Returns `(imported_name, local_name)` for each one.
    fn named_imports(&self, from: &str) -> impl Iterator<Item = (&'static str, &'static str)>;

    /// The path literal of each import, each export with `from`, and each `import("./x")`.
    ///
    /// Returns `(is_type, literal)` for each one. `is_type` is true if it gives only types: `import type {A}`, or `import {type A, type B}`.
    fn import_sources(&self) -> impl Iterator<Item = (bool, &'static StringLiteral<'static>)>;

    /// The top-level `const` with the name `name` and a value.
    fn find_const(&self, name: &str) -> Option<Const<'_>>;

    /// The symbol that the reference reads. `None` for a name that the file does not declare, such as `setTimeout`.
    fn symbol(&self, reference: &IdentifierReference) -> Option<SymbolId>;

    /// `value` of `Name = "value"`. `None` for a member with a different value or with no value.
    fn enum_value(&self, member: &TSEnumMember<'static>) -> Option<&'static str>;

    /// Each field of the interface, by its name.
    fn interface_fields<'a>(&self, interface: &'a TSInterfaceDeclaration<'static>) -> BTreeMap<&'static str, &'a TSPropertySignature<'static>>;
}

impl TsFileExt for TsFile {
    fn named_imports(&self, from: &str) -> impl Iterator<Item = (&'static str, &'static str)> {
        let specifiers = self.imports().filter(move |(_, path)| *path == from).flat_map(|(import, _)| import.specifiers.iter().flatten());
        specifiers.filter_map(|specifier| {
            let ImportDeclarationSpecifier::ImportSpecifier(specifier) = specifier else { return None };
            Some((specifier.imported.name().as_str(), specifier.local.name.as_str()))
        })
    }

    fn import_sources(&self) -> impl Iterator<Item = (bool, &'static StringLiteral<'static>)> {
        self.semantic.nodes().iter().filter_map(|node| {
            let kind = node.kind();
            if let AstKind::ImportDeclaration(import) = kind {
                let is_type_name = |name: &ImportDeclarationSpecifier| matches!(name, ImportDeclarationSpecifier::ImportSpecifier(name) if name.import_kind.is_type());
                // An import without names, such as `import "./x"`, runs the file, so it is a value import.
                let only_type_names = import.specifiers.as_ref().is_some_and(|names| !names.is_empty() && names.iter().all(is_type_name));
                Some((import.import_kind.is_type() || only_type_names, &import.source))
            } else if let AstKind::ExportFromDeclaration(export) = kind {
                let names = &export.specifiers;
                let only_type_names = !names.is_empty() && names.iter().all(|name| name.export_kind.is_type());
                Some((export.export_kind.is_type() || only_type_names, &export.source))
            } else if let AstKind::ExportAllDeclaration(export) = kind {
                Some((export.export_kind.is_type(), &export.source))
            } else if let AstKind::ImportExpression(import) = kind
                && let Expression::StringLiteral(literal) = &import.source
            {
                Some((false, &**literal))
            } else {
                None
            }
        })
    }

    fn find_const(&self, name: &str) -> Option<Const<'_>> {
        self.consts().find(|constant| constant.id.name == name)
    }

    fn symbol(&self, reference: &IdentifierReference) -> Option<SymbolId> {
        self.semantic.scoping().get_reference(reference.reference_id.get()?).symbol_id()
    }

    fn enum_value(&self, member: &TSEnumMember<'static>) -> Option<&'static str> {
        let Some(Expression::StringLiteral(value)) = &member.initializer else { return None };
        Some(self.string(value))
    }

    fn interface_fields<'a>(&self, interface: &'a TSInterfaceDeclaration<'static>) -> BTreeMap<&'static str, &'a TSPropertySignature<'static>> {
        let properties = interface
            .body
            .body
            .iter()
            .filter_map(|member| if let TSSignature::TSPropertySignature(property) = member { Some(property) } else { None });
        properties.filter_map(|property| Some((self.property_name(&property.key)?, &**property))).collect()
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use oxc_ast::AstKind;
    use oxc_ast::ast::Declaration;

    use ian_lint_core::file::ts::TsFile;

    use super::TsFileExt as _;

    #[test]
    fn named_imports_are_the_names_from_one_path() {
        let source = "import {a, type B as C} from \"x\";\nimport d, * as e from \"x\";\nimport {f} from \"y\";\nimport {g} from \"x\";";
        let file = TsFile::parse(Path::new("a.ts"), source).unwrap();
        assert_eq!(file.named_imports("x").collect::<Vec<_>>(), [("a", "a"), ("B", "C"), ("g", "g")]);
    }

    #[test]
    fn import_sources_are_the_paths_of_imports_and_exports() {
        let source = "\
import {a} from \"a\";
import type {B} from \"b\";
export {c} from \"c\";
export type {D} from \"d\";
export * from \"e\";
const f = () => import(\"f\");
const g = import(f);
export {f};
";
        let file = TsFile::parse(Path::new("a.ts"), source).unwrap();
        let sources: Vec<_> = file.import_sources().map(|(is_type, literal)| (is_type, file.string(literal))).collect();
        assert_eq!(sources, [(false, "a"), (true, "b"), (false, "c"), (true, "d"), (false, "e"), (false, "f")]);
    }

    #[test]
    fn an_import_source_is_a_type_only_if_each_name_is_a_type() {
        let source = "\
import {type A, type B} from \"a\";
import {type A, b} from \"b\";
import c, {type C} from \"c\";
import {} from \"d\";
import \"e\";
export {type F} from \"f\";
export {type G, g} from \"g\";
export {} from \"h\";
export type * from \"i\";
";
        let file = TsFile::parse(Path::new("a.ts"), source).unwrap();
        let types: Vec<_> = file.import_sources().filter(|(is_type, _)| *is_type).map(|(_, literal)| file.string(literal)).collect();
        assert_eq!(types, ["a", "f", "i"]);
    }

    #[test]
    fn find_const_finds_a_const_at_the_top_level_by_its_name() {
        let file = TsFile::parse(Path::new("a.ts"), "const a = 1;\nlet b = 2;\nfunction c() { const d = 3; }").unwrap();
        assert_eq!(["a", "b", "d"].map(|name| file.find_const(name).is_some()), [true, false, false]);
    }

    #[test]
    fn symbol_is_only_of_a_name_that_the_file_declares() {
        let file = TsFile::parse(Path::new("a.ts"), "const a = 1;\na;\nb;").unwrap();
        let symbols: Vec<bool> = file
            .semantic
            .nodes()
            .iter()
            .filter_map(|node| {
                if let AstKind::IdentifierReference(reference) = node.kind() {
                    Some(file.symbol(reference).is_some())
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(symbols, [true, false]);
    }

    #[test]
    fn enum_value_is_only_of_a_member_with_a_string() {
        let file = TsFile::parse(Path::new("a.ts"), "enum A { B = \"b\", C = 1, D }").unwrap();
        let Some((_, Declaration::TSEnumDeclaration(declaration))) = file.declarations().next() else {
            panic!("the source has one enum")
        };
        let values: Vec<_> = declaration.body.members.iter().map(|member| file.enum_value(member)).collect();
        assert_eq!(values, [Some("b"), None, None]);
    }
}
