// The module index import `{specifier}` is not `registerModule` or a module class.
// Import only `registerModule` from `ian-framework-fe` and one module class from each module folder.
// The module index does not import `registerModule` from `ian-framework-fe`.
// Import `registerModule` from `ian-framework-fe`.
// The module index does not declare `ModuleMap` in `ian-framework-fe`.
// Declare module `ian-framework-fe` with interface `ModuleMap`.
// The module index does not register `{Module}Module`.
// Call `registerModule("{module}", new {Module}Module());`.
// `module/index.ts` has code outside the module registration shape.
// Keep only module imports, the `ModuleMap` declaration, and the `registerModule` calls.
// Why a lint rule: Module registration has one shape, so each module is in `ModuleMap` and has one instance.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::ts::TsFile;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::Node;
use crate::file::ts::node::NodeIndex;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "module-registration",
    reason: "Module registration has one shape, so each module is in `ModuleMap` and has one instance.",
};

const BASE: &str = "Module";
const REGISTER: &str = "registerModule";
const MODULE_MAP: &str = "ModuleMap";
const PACKAGE: &str = "ian-framework-fe";

pub fn diagnose(path: &Path, file: &TsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = Place::new(path, srcs);
    if !place.is_file("module/index.ts") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    let mut has_module_map = false;
    let mut modules = Vec::new();
    for (statement, node) in children(file, 0) {
        match node.kind {
            Kind::Import { from, is_type } => {
                if let Some(module) = check_index_import(&mut diagnostics, path, file, statement, from, is_type) {
                    modules.push(module);
                }
            }
            Kind::ExpressionStatement { expression } if is_register_call(file, expression) => {}
            Kind::ModuleDeclaration { name: PACKAGE, is_declare: true } if is_module_map(file, statement) => has_module_map = true,
            _ => diagnostics.push(Diagnostic::new(path, node.line, node.column, RULE, "`module/index.ts` has code outside the module registration shape.",
                format!("Keep only module imports, the `{MODULE_MAP}` declaration, and the `{REGISTER}` calls."),)),
        }
    }
    if !imports(file, PACKAGE)
        .iter()
        .any(|(imported, _)| *imported == REGISTER)
    {
        diagnostics.push(Diagnostic::new(
            path,
            1,
            1,
            RULE,
            format!("The module index does not import `{REGISTER}` from `{PACKAGE}`."),
            format!("Import `{REGISTER}` from `{PACKAGE}`."),
        ));
    }
    if !has_module_map {
        diagnostics.push(Diagnostic::new(
            path,
            1,
            1,
            RULE,
            format!("The module index does not declare `{MODULE_MAP}` in `{PACKAGE}`."),
            format!("Declare module `{PACKAGE}` with interface `{MODULE_MAP}`."),
        ));
    }
    for module in modules {
        if !children(file, 0).any(|(_, statement)| {
            is_module_registration(file, &statement.kind, &module.class, &module.key)
        }) {
            diagnostics.push(Diagnostic::new(
                path,
                module.line,
                module.column,
                RULE,
                format!("The module index does not register `{}`.", module.class),
                format!(
                    "Call `{REGISTER}(\"{}\", new {}());`.",
                    module.key, module.class
                ),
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

fn check_index_import(
    diagnostics: &mut Vec<Diagnostic>,
    path: &Path,
    file: &TsFile,
    import: NodeIndex,
    from: &str,
    is_type: bool,
) -> Option<ModuleImport> {
    let single = if is_type {
        None
    } else {
        single_import(file, import)
    };
    let is_single = |name: &str| {
        single.is_some_and(|(imported, local, type_only)| {
            imported == name && local == name && !type_only
        })
    };
    if from == PACKAGE && is_single(REGISTER) {
        return None;
    }
    let node = &file.nodes[import];
    if let Some(folder) = module_folder(from) {
        let class = format!("{}{BASE}", pascal_case(folder));
        if is_single(&class) {
            return Some(ModuleImport {
                class,
                key: camel_case(folder),
                line: node.line,
                column: node.column,
            });
        }
    }
    diagnostics.push(Diagnostic::new(path, node.line, node.column, RULE, format!("The module index import `{from}` is not `{REGISTER}` or a module class."),
        format!("Import only `{REGISTER}` from `{PACKAGE}` and one module class from each module folder."),));
    None
}

/// The imported name, the local name, and if it has `type`, when the import is only one `{x}`.
fn single_import<'a>(file: &TsFile<'a>, import: NodeIndex) -> Option<(&'a str, &'a str, bool)> {
    let mut names = children(file, import).filter(|(_, child)| {
        matches!(
            child.kind,
            Kind::ImportName { .. } | Kind::ImportDefault { .. } | Kind::ImportNamespace
        )
    });
    let (Some((_, name)), None) = (names.next(), names.next()) else {
        return None;
    };
    let Kind::ImportName {
        imported,
        local,
        is_type,
    } = name.kind
    else {
        return None;
    };
    Some((imported, local, is_type))
}

fn module_folder(source: &str) -> Option<&str> {
    let name = source
        .strip_prefix("./")
        .or_else(|| source.strip_prefix("module/"))?;
    if name.is_empty() || name.contains('/') {
        return None;
    }
    Some(name)
}

fn is_register_call(file: &TsFile, expression: NodeIndex) -> bool {
    let Kind::Call { callee, .. } = &file.nodes[expression].kind else {
        return false;
    };
    identifier_name(file, *callee) == Some(REGISTER)
}

fn is_module_registration(file: &TsFile, statement: &Kind, class: &str, key: &str) -> bool {
    let Kind::ExpressionStatement { expression } = statement else {
        return false;
    };
    let Kind::Call { callee, arguments } = &file.nodes[*expression].kind else {
        return false;
    };
    let [name, new] = arguments[..] else {
        return false;
    };
    let Kind::New {
        callee: module,
        arguments: new_arguments,
    } = &file.nodes[new].kind
    else {
        return false;
    };
    identifier_name(file, *callee) == Some(REGISTER)
        && matches!(&file.nodes[name].kind, Kind::String { value } if *value == key)
        && identifier_name(file, *module) == Some(class)
        && new_arguments.is_empty()
}

/// The block of the module declaration at `module` has only the interface `ModuleMap`.
fn is_module_map(file: &TsFile, module: NodeIndex) -> bool {
    let Some((block, _)) =
        children(file, module).find(|(_, child)| matches!(child.kind, Kind::ModuleBlock))
    else {
        return false;
    };
    let mut statements = children(file, block);
    matches!(
        (statements.next(), statements.next()),
        (Some((_, interface)), None) if matches!(interface.kind, Kind::TypeDeclaration { name: MODULE_MAP, is_interface: true, .. })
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
fn children<'f, 'a>(
    file: &'f TsFile<'a>,
    index: NodeIndex,
) -> impl Iterator<Item = (NodeIndex, &'f Node<'a>)> {
    let descendants = file
        .nodes
        .iter()
        .enumerate()
        .skip(index + 1)
        .take_while(move |(_, node)| node.parent >= Some(index));
    descendants.filter(move |(_, node)| node.parent == Some(index))
}

/// The name, when the expression at `index` is a name.
fn identifier_name<'a>(file: &TsFile<'a>, index: NodeIndex) -> Option<&'a str> {
    let Kind::Identifier { name, .. } = file.nodes[index].kind else {
        return None;
    };
    Some(name)
}

/// The imported name and the local name of each `{x as y}` in the imports from `specifier`.
fn imports<'a>(file: &TsFile<'a>, specifier: &str) -> Vec<(&'a str, &'a str)> {
    let mut names = Vec::new();
    for (import, node) in children(file, 0) {
        if !matches!(node.kind, Kind::Import { from, .. } if from == specifier) {
            continue;
        }
        for (_, item) in children(file, import) {
            if let Kind::ImportName {
                imported, local, ..
            } = item.kind
            {
                names.push((imported, local));
            }
        }
    }
    names
}
