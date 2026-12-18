// The type `{name}` is in the `index.ts` of a module.
// Move the type to `types.ts`.
// The module has no exported class `{StateModule}StateModule` that extends `StateModule`.
// Write the module as `export class {StateModule}StateModule extends StateModule<{StateModule}Store>`.
// The module does not import `StateModule` from `ian-framework-frontend`.
// Import `StateModule` from `ian-framework-frontend`.
// The module has no constant `initialStore`.
// Declare `const initialStore` with the store type from `./type`.
// The type of `initialStore` does not come from `./type`.
// Give `initialStore` the store type from `./type`.
// The `index.ts` of a module has code that is not `initialStore` or the module class.
// Keep only `initialStore` and the module class in the file.
// Why a lint rule: Each module has the same shape, and only a page or a module gets the module, through `this.modules`.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::PackageRelativePath;
use crate::file::ts::ParsedTypeScriptFile;
use crate::file::ts::declared::DeclarationKind;
use crate::file::ts::kind::TsNodeKind;
use crate::file::ts::node::NodeIndex;
use crate::file::ts::node::TsNode;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "state-module-class-shape",
    reason: Some("Each module has the same shape, and only a page or a module gets the module, through `this.modules`."),
};

const BASE: &str = "StateModule";
const PACKAGE: &str = "ian-framework-frontend";
const INITIAL: &str = "initialStore";
const TYPES: &str = "./types";

pub fn diagnose(path: &Path, file: &ParsedTypeScriptFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = PackageRelativePath::new(path, srcs);
    let ["module", folder, "index.ts"] = place.parts()[..] else {
        return Vec::new();
    };
    let class = format!("{}Module", pascal_case(folder));
    let mut diagnostics = Vec::new();
    if !imports(file, PACKAGE).iter().any(|(imported, local)| *imported == BASE && *local == BASE) {
        diagnostics.push(Diagnostic::ian_project_lint(
            path,
            1,
            1,
            RULE,
            format!("The module does not import `{BASE}` from `{PACKAGE}`."),
            format!("Import `{BASE}` from `{PACKAGE}`."),
        ));
    }
    match constant(file, INITIAL) {
        Constant::Absent => diagnostics.push(Diagnostic::ian_project_lint(
            path,
            1,
            1,
            RULE,
            format!("The module has no constant `{INITIAL}`."),
            format!("Declare `const {INITIAL}` with the store type from `{TYPES}`."),
        )),
        Constant::Untyped(declarator) => {
            if let Some(declarator) = file.nodes.get(declarator) {
                report_type(&mut diagnostics, path, declarator);
            }
        }
        Constant::Typed(declarator, name) => {
            if !imports(file, TYPES).iter().any(|(_, local)| *local == name)
                && let Some(declarator) = file.nodes.get(declarator)
            {
                report_type(&mut diagnostics, path, declarator);
            }
        }
    }
    let has_class = children(file, 0).any(|(statement, _)| is_module_class(file, statement, &class));
    for (statement, node) in children(file, 0) {
        if matches!(node.kind, TsNodeKind::Import { .. }) {
            continue;
        }
        let (declared, _) = declaration(file, statement);
        if let TsNodeKind::TypeDeclaration { name, .. } = file.kind(declared) {
            diagnostics.push(Diagnostic::ian_project_lint(
                path,
                node.line,
                node.column,
                RULE,
                format!("The type `{name}` is in the `index.ts` of a module."),
                "Move the type to `types.ts`.",
            ));
            continue;
        }
        if is_module_class(file, statement, &class) || is_initial_store(file, declared) {
            continue;
        }
        if !has_class && matches!(file.kind(declared), TsNodeKind::Class { .. }) {
            continue;
        }
        diagnostics.push(Diagnostic::ian_project_lint(
            path,
            node.line,
            node.column,
            RULE,
            format!("The `index.ts` of a module has code that is not `{INITIAL}` or the module class."),
            format!("Keep only `{INITIAL}` and the module class in the file."),
        ));
    }
    if !has_class {
        diagnostics.push(Diagnostic::ian_project_lint(
            path,
            1,
            1,
            RULE,
            format!("The module has no exported class `{class}` that extends `{BASE}`."),
            format!("Write the module as `export class {class} extends {BASE}<{}Store>`.", pascal_case(folder)),
        ));
    }
    diagnostics
}

fn report_type(diagnostics: &mut Vec<Diagnostic>, path: &Path, declarator: &TsNode) {
    diagnostics.push(Diagnostic::ian_project_lint(
        path,
        declarator.line,
        declarator.column,
        RULE,
        format!("The type of `{INITIAL}` does not come from `{TYPES}`."),
        format!("Give `{INITIAL}` the store type from `{TYPES}`."),
    ));
}

fn is_module_class(file: &ParsedTypeScriptFile, statement: NodeIndex, name: &str) -> bool {
    let (class, exported) = declaration(file, statement);
    exported && matches!(file.kind(class), TsNodeKind::Class { name: Some(found), extends: Some(extends), .. } if found == name && extends == BASE)
}

fn is_initial_store(file: &ParsedTypeScriptFile, variables: NodeIndex) -> bool {
    if !matches!(file.kind(variables), TsNodeKind::Variables { is_const: true, .. }) {
        return false;
    }
    let mut declarators = children(file, variables).filter(|(_, child)| matches!(child.kind, TsNodeKind::Declarator { .. }));
    matches!(
        (declarators.next(), declarators.next()),
        (Some((_, declarator)), None) if matches!(&declarator.kind, TsNodeKind::Declarator { declared: DeclarationKind::Name(name), .. } if name.text == INITIAL)
    )
}

fn pascal_case(name: &str) -> String {
    let mut out = String::new();
    for word in name.split(['-', '_']) {
        let mut chars = word.chars();
        let Some(first) = chars.next() else {
            continue;
        };
        out.extend(first.to_uppercase());
        out.push_str(chars.as_str());
    }
    out
}

/// The nodes directly in the node at `index`, in the order of the source.
fn children(file: &ParsedTypeScriptFile, index: NodeIndex) -> impl Iterator<Item = (NodeIndex, &TsNode)> {
    let descendants = file.nodes.iter().enumerate().skip(index + 1).take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}

/// The top-level declarations, and if each is exported with `export`.
fn declarations(file: &ParsedTypeScriptFile) -> impl Iterator<Item = (NodeIndex, &TsNode, bool)> {
    children(file, 0).filter_map(move |(index, node)| {
        if matches!(node.kind, TsNodeKind::Export) {
            children(file, index).next().map(|(declaration, exported)| (declaration, exported, true))
        } else {
            Some((index, node, false))
        }
    })
}

/// The imported name and the local name of each `{x as y}` in the imports from `specifier`.
fn imports<'a>(file: &'a ParsedTypeScriptFile, specifier: &str) -> Vec<(&'a str, &'a str)> {
    let mut names = Vec::new();
    for (import, node) in children(file, 0) {
        if !matches!(&node.kind, TsNodeKind::Import { from, .. } if from == specifier) {
            continue;
        }
        for (_, item) in children(file, import) {
            if let TsNodeKind::ImportName { imported, local, .. } = &item.kind {
                names.push((imported.as_str(), local.as_str()));
            }
        }
    }
    names
}

enum Constant<'a> {
    Absent,
    Untyped(NodeIndex),
    Typed(NodeIndex, &'a str),
}

/// The declarator of the top-level constant `name`, with the name of its type. The type of an arrow function is its
/// return type.
fn constant<'a>(file: &'a ParsedTypeScriptFile, name: &str) -> Constant<'a> {
    for (variables, node, _) in declarations(file) {
        if !matches!(node.kind, TsNodeKind::Variables { is_const: true, .. }) {
            continue;
        }
        for (declarator, child) in children(file, variables) {
            let TsNodeKind::Declarator {
                declared: DeclarationKind::Name(declared),
                type_annotation,
                init,
            } = &child.kind
            else {
                continue;
            };
            if declared.text != name {
                continue;
            }
            let annotation = match init.map(|init| file.kind(init)) {
                Some(TsNodeKind::Function(function)) if function.is_arrow => function.return_type,
                _ => *type_annotation,
            };
            // A type is a plain name: `Type` and `Type<T>`, and not `A.Type`.
            return match annotation.map(|annotation| file.kind(annotation)) {
                Some(TsNodeKind::TypeReference { name: type_name }) if !type_name.contains('.') => Constant::Typed(declarator, type_name),
                _ => Constant::Untyped(declarator),
            };
        }
    }
    Constant::Absent
}

/// The declaration of the top-level statement at `index`, and if it is exported with `export`.
fn declaration(file: &ParsedTypeScriptFile, index: NodeIndex) -> (NodeIndex, bool) {
    if matches!(file.kind(index), TsNodeKind::Export)
        && let Some((declaration, _)) = children(file, index).next()
    {
        (declaration, true)
    } else {
        (index, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::Diagnostic;
    use crate::rule::ts::tests::with_srcs;
    use std::path::{Path, PathBuf};

    fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
        with_srcs(Path::new(path), source, &[PathBuf::from("web/src")], diagnose)
    }

    const SOURCE: &str = "\
import {StateModule} from \"ian-framework-frontend\";
import type {UserSettingStore} from \"./types\";

const initialStore: UserSettingStore = {name: null};

export class UserSettingModule extends StateModule<UserSettingStore> {
    constructor() {
        super(initialStore);
    }
}
";

    #[test]
    fn a_module_with_the_class_passes() {
        assert!(diagnostics("web/src/module/user-setting/index.ts", SOURCE).is_empty());
    }

    #[test]
    fn a_file_that_is_not_the_index_of_a_module_passes() {
        let source = "export interface UserSettingStore {}\n";
        for path in ["web/src/module/user-setting/types.ts", "web/src/module/index.ts", "web/src/util/index.ts"] {
            assert!(diagnostics(path, source).is_empty());
        }
    }

    #[test]
    fn a_type_in_the_index_of_a_module_fails() {
        let source = SOURCE.replace("const initialStore", "interface Local {}\nexport type Name = string;\nconst initialStore");
        let found = diagnostics("web/src/module/user-setting/index.ts", &source);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].line, 4);
        assert_eq!(found[0].rule.id, "state-module-class-shape");
        assert_eq!(found[0].problem, "The type `Local` is in the `index.ts` of a module.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Move the type to `types.ts`.");
        assert_eq!(found[1].line, 5);
    }

    #[test]
    fn a_module_with_a_different_class_fails() {
        let source = "\
import {StateModule} from \"ian-framework-frontend\";
import type {Store} from \"./types\";

const initialStore: Store = {};

export class Settings extends StateModule<Store> {}
";
        let found = diagnostics("web/src/module/user-setting/index.ts", source);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 1);
        assert_eq!(found[0].problem, "The module has no exported class `UserSettingModule` that extends `StateModule`.");
        assert_eq!(
            found[0].fix.as_deref().unwrap_or_default(),
            "Write the module as `export class UserSettingModule extends StateModule<UserSettingStore>`."
        );
    }

    #[test]
    fn a_module_with_no_module_import_or_no_initial_store_fails() {
        let source = SOURCE
            .replace("import {StateModule}", "import {StateModule as Base}")
            .replace("const initialStore: UserSettingStore = {name: null};\n", "");
        let found = diagnostics("web/src/module/user-setting/index.ts", &source);
        let problems: Vec<_> = found.iter().map(|item| item.problem.as_str()).collect();
        assert_eq!(
            problems,
            ["The module does not import `StateModule` from `ian-framework-frontend`.", "The module has no constant `initialStore`.",]
        );
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Import `StateModule` from `ian-framework-frontend`.");
        assert_eq!(found[1].fix.as_deref().unwrap_or_default(), "Declare `const initialStore` with the store type from `./types`.");
    }

    #[test]
    fn an_initial_store_with_a_type_that_is_not_from_types_fails() {
        for line in [
            "const initialStore = {name: null};",
            "const initialStore: Local = {name: null};",
            "const initialStore: {name: null} = {name: null};",
        ] {
            let source = SOURCE.replace("const initialStore: UserSettingStore = {name: null};", line);
            let found = diagnostics("web/src/module/user-setting/index.ts", &source);
            assert_eq!(found.len(), 1);
            assert_eq!(found[0].line, 4);
            assert_eq!(found[0].problem, "The type of `initialStore` does not come from `./types`.");
            assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Give `initialStore` the store type from `./types`.");
        }
    }

    #[test]
    fn an_initial_store_that_is_a_function_passes() {
        let source = SOURCE.replace("const initialStore: UserSettingStore = {name: null};", "const initialStore = (): UserSettingStore => ({name: null});");
        assert!(diagnostics("web/src/module/user-setting/index.ts", &source).is_empty());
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
            let found = diagnostics("web/src/module/user-setting/index.ts", &source);
            assert_eq!(found.len(), 1);
            assert_eq!(found[0].problem, "The `index.ts` of a module has code that is not `initialStore` or the module class.");
            assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Keep only `initialStore` and the module class in the file.");
        }
    }
}
