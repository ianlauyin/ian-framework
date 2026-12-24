use std::ffi::OsStr;
use std::path::Path;

use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::Class;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::Expression;
use oxc_ast::ast::ImportDeclarationSpecifier;
use oxc_ast::ast::Statement;
use oxc_ast::ast::TSType;
use oxc_ast::ast::TSTypeName;
use oxc_ast::ast::VariableDeclarationKind;
use oxc_span::GetSpan as _;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::Const;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "module-shape",
    reason: Some("Each module has the same shape, and only a page or a module gets the module, through `this.modules`."),
};

const BASE: &str = "Module";
const PACKAGE: &str = "ian-framework-fe";
const INITIAL: &str = "initialStore";
const TYPES: &str = "./type";

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let parts: Vec<_> = path.iter().filter_map(OsStr::to_str).collect();
    let ["src", "module", folder, "index.ts"] = *parts else { return Vec::new() };
    let class_name = format!("{}{BASE}", pascal_case(folder));
    let mut diagnostics = Vec::new();
    if !imports(file, PACKAGE).any(|(imported, local)| imported == BASE && local == BASE) {
        let problem = format!("The module does not import `{BASE}` from `{PACKAGE}`.");
        let fix = format!("Import `{BASE}` from `{PACKAGE}`.");
        diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
    }
    if let Some(constant) = file.consts().find(|constant| constant.id.name == INITIAL) {
        if !type_name(&constant).is_some_and(|name| imports(file, TYPES).any(|(_, local)| local == name)) {
            let (line, column) = file.position(constant.declarator.span.start);
            let problem = format!("The type of `{INITIAL}` does not come from `{TYPES}`.");
            let fix = format!("Give `{INITIAL}` the store type from `{TYPES}`.");
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    } else {
        let problem = format!("The module has no constant `{INITIAL}`.");
        let fix = format!("Declare `const {INITIAL}` with the store type from `{TYPES}`.");
        diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
    }
    let is_module_class = |exported: bool, declaration: &Declaration<'static>| {
        let Declaration::ClassDeclaration(class) = declaration else { return false };
        exported && class.id.as_ref().is_some_and(|id| id.name == class_name.as_str()) && base_name(class) == Some(BASE)
    };
    let has_class = file.declarations().any(|(exported, declaration)| is_module_class(exported, declaration));
    for statement in &file.semantic.nodes().program().body {
        if matches!(statement, Statement::ImportDeclaration(_)) {
            continue;
        }
        let (line, column) = file.position(statement.span().start);
        let declaration = if let Statement::ExportDeclaration(export) = statement {
            Some((true, &export.declaration))
        } else {
            statement.as_declaration().map(|declaration| (false, declaration))
        };
        if let Some((exported, declaration)) = declaration {
            if let Some(name) = declared_type(declaration) {
                let problem = format!("The type `{name}` is in the `index.ts` of a module.");
                diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, "Move the type to `type.ts`."));
                continue;
            }
            // Without the module class, a class is the module class with an error. The last diagnostic reports it.
            let is_wrong_module_class = !has_class && matches!(declaration, Declaration::ClassDeclaration(_));
            if is_module_class(exported, declaration) || is_initial_store(declaration) || is_wrong_module_class {
                continue;
            }
        }
        let problem = format!("The `index.ts` of a module has code that is not `{INITIAL}` or the module class.");
        let fix = format!("Keep only `{INITIAL}` and the module class in the file.");
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    if !has_class {
        let problem = format!("The module has no exported class `{class_name}` that extends `{BASE}`.");
        let fix = format!("Write the module as `export class {class_name} extends {BASE}<{}Store>`.", pascal_case(folder));
        diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
    }
    diagnostics
}

/// The name of the type alias or of the interface.
fn declared_type(declaration: &Declaration<'static>) -> Option<&'static str> {
    if let Declaration::TSTypeAliasDeclaration(alias) = declaration {
        Some(alias.id.name.as_str())
    } else if let Declaration::TSInterfaceDeclaration(interface) = declaration {
        Some(interface.id.name.as_str())
    } else {
        None
    }
}

/// `const initialStore = ...;` with no other name in the statement.
fn is_initial_store(declaration: &Declaration<'static>) -> bool {
    let Declaration::VariableDeclaration(variables) = declaration else { return false };
    let [declarator] = variables.declarations.as_slice() else { return false };
    variables.kind == VariableDeclarationKind::Const && matches!(&declarator.id, BindingPattern::BindingIdentifier(id) if id.name == INITIAL)
}

/// The base class, when it is a plain name.
fn base_name(class: &Class<'static>) -> Option<&'static str> {
    let Expression::Identifier(base) = class.heritage.as_ref()?.expression.without_parentheses() else {
        return None;
    };
    Some(base.name.as_str())
}

fn pascal_case(name: &str) -> String {
    let mut out = String::new();
    for word in name.split(['-', '_']) {
        let mut chars = word.chars();
        let Some(first) = chars.next() else { continue };
        out.extend(first.to_uppercase());
        out.push_str(chars.as_str());
    }
    out
}

/// The imported name and the local name of each `{x as y}` in the imports from `from`.
fn imports<'a>(file: &'a TsFile, from: &str) -> impl Iterator<Item = (&'a str, &'a str)> {
    let specifiers = file.imports().filter(move |(_, path)| *path == from).flat_map(|(import, _)| import.specifiers.iter().flatten());
    specifiers.filter_map(|specifier| {
        let ImportDeclarationSpecifier::ImportSpecifier(specifier) = specifier else { return None };
        Some((specifier.imported.name().as_str(), specifier.local.name.as_str()))
    })
}

/// The name of the type of the constant. The type of an arrow function is its return type. A type is a plain name:
/// `Type` and `Type<T>`, and not `A.Type`.
fn type_name(constant: &Const) -> Option<&'static str> {
    let annotation = if let Expression::ArrowFunctionExpression(arrow) = constant.value {
        &arrow.return_type
    } else {
        &constant.declarator.type_annotation
    };
    let TSType::TSTypeReference(reference) = &annotation.as_ref()?.type_annotation else { return None };
    let TSTypeName::IdentifierReference(name) = &reference.type_name else { return None };
    Some(name.name.as_str())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use ian_lint_core::diagnostic::Diagnostic;

    use super::diagnose;

    use crate::ts::tests::with_source;

    fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
        with_source(Path::new(path), source, diagnose)
    }

    const SOURCE: &str = "\
import {Module} from \"ian-framework-fe\";
import type {UserSettingStore} from \"./type\";

const initialStore: UserSettingStore = {name: null};

export class UserSettingModule extends Module<UserSettingStore> {
    constructor() {
        super(initialStore);
    }
}
";

    #[test]
    fn a_module_with_the_class_passes() {
        assert!(diagnostics("src/module/user-setting/index.ts", SOURCE).is_empty());
    }

    #[test]
    fn a_file_that_is_not_the_index_of_a_module_passes() {
        let source = "export interface UserSettingStore {}\n";
        for path in ["src/module/user-setting/type.ts", "src/module/index.ts", "src/util/index.ts"] {
            assert!(diagnostics(path, source).is_empty());
        }
    }

    #[test]
    fn a_type_in_the_index_of_a_module_fails() {
        let source = SOURCE.replace("const initialStore", "interface Local {}\nexport type Name = string;\nconst initialStore");
        let found = diagnostics("src/module/user-setting/index.ts", &source);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].line, 4);
        assert_eq!(found[0].rule.id, "module-shape");
        assert_eq!(found[0].problem, "The type `Local` is in the `index.ts` of a module.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Move the type to `type.ts`.");
        assert_eq!(found[1].line, 5);
    }

    #[test]
    fn a_module_with_a_different_class_fails() {
        let source = "\
import {Module} from \"ian-framework-fe\";
import type {Store} from \"./type\";

const initialStore: Store = {};

export class Settings extends Module<Store> {}
";
        let found = diagnostics("src/module/user-setting/index.ts", source);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 1);
        assert_eq!(found[0].problem, "The module has no exported class `UserSettingModule` that extends `Module`.");
        assert_eq!(
            found[0].fix.as_deref().unwrap_or_default(),
            "Write the module as `export class UserSettingModule extends Module<UserSettingStore>`."
        );
    }

    #[test]
    fn a_module_with_no_module_import_or_no_initial_store_fails() {
        let source = SOURCE
            .replace("import {Module}", "import {Module as Base}")
            .replace("const initialStore: UserSettingStore = {name: null};\n", "");
        let found = diagnostics("src/module/user-setting/index.ts", &source);
        let problems: Vec<_> = found.iter().map(|item| item.problem.as_str()).collect();
        assert_eq!(
            problems,
            ["The module does not import `Module` from `ian-framework-fe`.", "The module has no constant `initialStore`.",]
        );
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Import `Module` from `ian-framework-fe`.");
        assert_eq!(found[1].fix.as_deref().unwrap_or_default(), "Declare `const initialStore` with the store type from `./type`.");
    }

    #[test]
    fn an_initial_store_with_a_type_that_is_not_from_types_fails() {
        for line in [
            "const initialStore = {name: null};",
            "const initialStore: Local = {name: null};",
            "const initialStore: {name: null} = {name: null};",
        ] {
            let source = SOURCE.replace("const initialStore: UserSettingStore = {name: null};", line);
            let found = diagnostics("src/module/user-setting/index.ts", &source);
            assert_eq!(found.len(), 1);
            assert_eq!(found[0].line, 4);
            assert_eq!(found[0].problem, "The type of `initialStore` does not come from `./type`.");
            assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Give `initialStore` the store type from `./type`.");
        }
    }

    #[test]
    fn an_initial_store_that_is_a_function_passes() {
        let source = SOURCE.replace("const initialStore: UserSettingStore = {name: null};", "const initialStore = (): UserSettingStore => ({name: null});");
        assert!(diagnostics("src/module/user-setting/index.ts", &source).is_empty());
    }

    #[test]
    fn other_code_in_the_index_of_a_module_fails() {
        for line in [
            "const helper = 1;",
            "const noRates = (): Record<string, number> => ({});",
            "export const other = 1;",
            "function helper() {}",
        ] {
            let source = format!("{SOURCE}\n{line}\n");
            let found = diagnostics("src/module/user-setting/index.ts", &source);
            assert_eq!(found.len(), 1);
            assert_eq!(found[0].problem, "The `index.ts` of a module has code that is not `initialStore` or the module class.");
            assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Keep only `initialStore` and the module class in the file.");
        }
    }
}
