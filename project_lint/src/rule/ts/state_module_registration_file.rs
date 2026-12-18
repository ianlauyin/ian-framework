// The module index import `{specifier}` is not `registerStateModule` or a module class.
// Import only `registerStateModule` from `ian-framework-frontend` and one module class from each module folder.
// The module index does not import `registerStateModule` from `ian-framework-frontend`.
// Import `registerStateModule` from `ian-framework-frontend`.
// The module index does not declare `StateModuleRegistry` in `ian-framework-frontend`.
// Declare module `ian-framework-frontend` with interface `StateModuleRegistry`.
// The module index does not register `{StateModule}StateModule`.
// Call `registerStateModule("{module}", new {StateModule}StateModule());`.
// `module/index.ts` has code outside the module registration shape.
// Keep only module imports, the `StateModuleRegistry` declaration, and the `registerStateModule` calls.
// Why a lint rule: StateModule registration has one shape, so each module is in `StateModuleRegistry` and has one instance.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::PackageRelativePath;
use crate::file::ts::ParsedTypeScriptFile;
use crate::file::ts::kind::TsNodeKind;
use crate::file::ts::node::NodeIndex;
use crate::file::ts::node::TsNode;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "state-module-registration-file",
    reason: Some("StateModule registration has one shape, so each module is in `StateModuleRegistry` and has one instance."),
};

const REGISTER: &str = "registerStateModule";
const MODULE_MAP: &str = "StateModuleRegistry";
const PACKAGE: &str = "ian-framework-frontend";

pub fn diagnose(path: &Path, file: &ParsedTypeScriptFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = PackageRelativePath::new(path, srcs);
    if !place.is_file("module/index.ts") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    let mut has_module_map = false;
    let mut modules = Vec::new();
    for (statement, node) in children(file, 0) {
        if let TsNodeKind::Import { from, is_type } = &node.kind {
            if let Some(module) = check_index_import(&mut diagnostics, path, file, statement, from, *is_type) {
                modules.push(module);
            }
        } else if let TsNodeKind::ExpressionStatement { expression } = &node.kind
            && is_register_call(file, *expression)
        {
        } else if let TsNodeKind::ModuleDeclaration { name, is_declare: true } = &node.kind
            && name == PACKAGE
            && is_module_map(file, statement)
        {
            has_module_map = true;
        } else {
            diagnostics.push(Diagnostic::ian_project_lint(
                path,
                node.line,
                node.column,
                RULE,
                "`module/index.ts` has code outside the module registration shape.",
                format!("Keep only module imports, the `{MODULE_MAP}` declaration, and the `{REGISTER}` calls."),
            ));
        }
    }
    if !imports(file, PACKAGE).iter().any(|(imported, _)| *imported == REGISTER) {
        diagnostics.push(Diagnostic::ian_project_lint(
            path,
            1,
            1,
            RULE,
            format!("The module index does not import `{REGISTER}` from `{PACKAGE}`."),
            format!("Import `{REGISTER}` from `{PACKAGE}`."),
        ));
    }
    if !has_module_map {
        diagnostics.push(Diagnostic::ian_project_lint(
            path,
            1,
            1,
            RULE,
            format!("The module index does not declare `{MODULE_MAP}` in `{PACKAGE}`."),
            format!("Declare module `{PACKAGE}` with interface `{MODULE_MAP}`."),
        ));
    }
    for module in modules {
        if !children(file, 0).any(|(_, statement)| is_module_registration(file, &statement.kind, &module.class, &module.key)) {
            diagnostics.push(Diagnostic::ian_project_lint(
                path,
                module.line,
                module.column,
                RULE,
                format!("The module index does not register `{}`.", module.class),
                format!("Call `{REGISTER}(\"{}\", new {}());`.", module.key, module.class),
            ));
        }
    }
    diagnostics
}

struct ModuleImport {
    class: String,
    key: String,
    line: u32,
    column: u32,
}

fn check_index_import(diagnostics: &mut Vec<Diagnostic>, path: &Path, file: &ParsedTypeScriptFile, import: NodeIndex, from: &str, is_type: bool) -> Option<ModuleImport> {
    let single = if is_type { None } else { single_import(file, import) };
    let is_single = |name: &str| single.is_some_and(|(imported, local, type_only)| imported == name && local == name && !type_only);
    if from == PACKAGE && is_single(REGISTER) {
        return None;
    }
    let node = file.nodes.get(import)?;
    if let Some(folder) = module_folder(from) {
        let class = format!("{}Module", pascal_case(folder));
        if is_single(&class) {
            return Some(ModuleImport {
                class,
                key: camel_case(folder),
                line: node.line,
                column: node.column,
            });
        }
    }
    diagnostics.push(Diagnostic::ian_project_lint(
        path,
        node.line,
        node.column,
        RULE,
        format!("The module index import `{from}` is not `{REGISTER}` or a module class."),
        format!("Import only `{REGISTER}` from `{PACKAGE}` and one module class from each module folder."),
    ));
    None
}

/// The imported name, the local name, and if it has `type`, when the import is only one `{x}`.
fn single_import(file: &ParsedTypeScriptFile, import: NodeIndex) -> Option<(&str, &str, bool)> {
    let mut names = children(file, import).filter(|(_, child)| matches!(child.kind, TsNodeKind::ImportName { .. } | TsNodeKind::ImportDefault { .. } | TsNodeKind::ImportNamespace));
    let (Some((_, name)), None) = (names.next(), names.next()) else {
        return None;
    };
    let TsNodeKind::ImportName { imported, local, is_type } = &name.kind else {
        return None;
    };
    Some((imported, local, *is_type))
}

fn module_folder(source: &str) -> Option<&str> {
    let name = source.strip_prefix("./").or_else(|| source.strip_prefix("module/"))?;
    if name.is_empty() || name.contains('/') {
        return None;
    }
    Some(name)
}

fn is_register_call(file: &ParsedTypeScriptFile, expression: NodeIndex) -> bool {
    let TsNodeKind::Call { callee, .. } = file.kind(expression) else {
        return false;
    };
    identifier_name(file, *callee) == Some(REGISTER)
}

fn is_module_registration(file: &ParsedTypeScriptFile, statement: &TsNodeKind, class: &str, key: &str) -> bool {
    let TsNodeKind::ExpressionStatement { expression } = statement else {
        return false;
    };
    let TsNodeKind::Call { callee, arguments } = file.kind(*expression) else {
        return false;
    };
    let [name, new] = arguments[..] else {
        return false;
    };
    let TsNodeKind::New {
        callee: module,
        arguments: new_arguments,
    } = file.kind(new)
    else {
        return false;
    };
    identifier_name(file, *callee) == Some(REGISTER)
        && matches!(file.kind(name), TsNodeKind::String { value } if *value == key)
        && identifier_name(file, *module) == Some(class)
        && new_arguments.is_empty()
}

/// The block of the module declaration at `module` has only the interface `StateModuleRegistry`.
fn is_module_map(file: &ParsedTypeScriptFile, module: NodeIndex) -> bool {
    let Some((block, _)) = children(file, module).find(|(_, child)| matches!(child.kind, TsNodeKind::ModuleBlock)) else {
        return false;
    };
    let mut statements = children(file, block);
    matches!(
        (statements.next(), statements.next()),
        (Some((_, interface)), None) if matches!(&interface.kind, TsNodeKind::TypeDeclaration { name, is_interface: true, .. } if name == MODULE_MAP)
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

fn camel_case(name: &str) -> String {
    let pascal = pascal_case(name);
    let mut chars = pascal.chars();
    let Some(first) = chars.next() else {
        return pascal;
    };
    first.to_lowercase().chain(chars).collect()
}

/// The nodes directly in the node at `index`, in the order of the source.
fn children(file: &ParsedTypeScriptFile, index: NodeIndex) -> impl Iterator<Item = (NodeIndex, &TsNode)> {
    let descendants = file.nodes.iter().enumerate().skip(index + 1).take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}

/// The name, when the expression at `index` is a name.
fn identifier_name(file: &ParsedTypeScriptFile, index: NodeIndex) -> Option<&str> {
    let TsNodeKind::Identifier { name, .. } = file.kind(index) else {
        return None;
    };
    Some(name)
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
import {registerStateModule} from \"ian-framework-frontend\";
import {UserSettingModule} from \"./user-setting\";

declare module \"ian-framework-frontend\" {
    interface StateModuleRegistry {
        userSetting: UserSettingModule;
    }
}

registerStateModule(\"userSetting\", new UserSettingModule());
";

    #[test]
    fn a_module_index_with_the_registration_shape_passes() {
        assert!(diagnostics("web/src/module/index.ts", SOURCE).is_empty());
    }

    #[test]
    fn a_file_that_is_not_the_module_index_passes() {
        for path in ["web/src/module/user-setting/index.ts", "web/src/util/index.ts"] {
            assert!(diagnostics(path, "const other = 1;\n").is_empty());
        }
    }

    #[test]
    fn a_module_index_with_an_alias_module_import_passes() {
        let source = SOURCE.replace("./user-setting", "module/user-setting");
        assert!(diagnostics("web/src/module/index.ts", &source).is_empty());
    }

    #[test]
    fn a_module_index_with_a_bad_import_fails() {
        for line in [
            "import {UserSettingModule} from \"./types\";",
            "import type {UserSettingModule} from \"./user-setting\";",
            "import {UserSettingModule as StateModule} from \"./user-setting\";",
            "import {StateModule} from \"ian-framework-frontend\";",
        ] {
            let source = SOURCE.replace("import {UserSettingModule} from \"./user-setting\";", line);
            let found = diagnostics("web/src/module/index.ts", &source);
            assert!(
                found
                    .iter()
                    .any(|item| item.problem == format!("The module index import `{}` is not `registerStateModule` or a module class.", import_source(line)))
            );
            assert_eq!(found[0].rule.id, "state-module-registration-file");
        }
    }

    #[test]
    fn a_module_index_without_the_register_import_or_module_map_fails() {
        let source = SOURCE.replace("import {registerStateModule} from \"ian-framework-frontend\";\n", "").replace(
            "declare module \"ian-framework-frontend\" {\n    interface StateModuleRegistry {\n        userSetting: UserSettingModule;\n    }\n}\n\n",
            "",
        );
        let found = diagnostics("web/src/module/index.ts", &source);
        let problems: Vec<_> = found.iter().map(|item| item.problem.as_str()).collect();
        assert_eq!(
            problems,
            [
                "The module index does not import `registerStateModule` from `ian-framework-frontend`.",
                "The module index does not declare `StateModuleRegistry` in `ian-framework-frontend`.",
            ]
        );
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Import `registerStateModule` from `ian-framework-frontend`.");
        assert_eq!(
            found[1].fix.as_deref().unwrap_or_default(),
            "Declare module `ian-framework-frontend` with interface `StateModuleRegistry`."
        );
    }

    #[test]
    fn a_module_index_without_a_registration_fails() {
        let source = SOURCE.replace("registerStateModule(\"userSetting\", new UserSettingModule());\n", "");
        let found = diagnostics("web/src/module/index.ts", &source);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 2);
        assert_eq!(found[0].problem, "The module index does not register `UserSettingModule`.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Call `registerStateModule(\"userSetting\", new UserSettingModule());`.");
    }

    #[test]
    fn a_module_index_with_a_wrong_registration_fails() {
        for line in [
            "registerStateModule(\"settings\", new UserSettingModule());",
            "registerStateModule(\"userSetting\", new OtherModule());",
            "registerStateModule(\"userSetting\", new UserSettingModule(1));",
            "registerStateModule(\"userSetting\");",
        ] {
            let source = SOURCE.replace("registerStateModule(\"userSetting\", new UserSettingModule());", line);
            let found = diagnostics("web/src/module/index.ts", &source);
            assert!(found.iter().any(|item| item.problem == "The module index does not register `UserSettingModule`."));
        }
    }

    #[test]
    fn other_code_in_a_module_index_fails() {
        for line in ["const helper = 1;", "export const other = 1;", "interface Local {}"] {
            let source = format!("{SOURCE}\n{line}\n");
            let found = diagnostics("web/src/module/index.ts", &source);
            assert_eq!(found.len(), 1);
            assert_eq!(found[0].problem, "`module/index.ts` has code outside the module registration shape.");
            assert_eq!(
                found[0].fix.as_deref().unwrap_or_default(),
                "Keep only module imports, the `StateModuleRegistry` declaration, and the `registerStateModule` calls."
            );
        }
    }

    fn import_source(line: &str) -> &str {
        line.rsplit_once("from \"").and_then(|(_, rest)| rest.strip_suffix("\";")).unwrap_or("")
    }
}
