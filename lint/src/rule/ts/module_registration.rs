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

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::ts::declaration::imports;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::NodeIndex;
use crate::file::ts::source::TsFile;
use crate::rule::Rule;
use crate::rule::report::RuleReport;
use crate::rule::ts::TsRule;

pub const RULE: Rule = Rule {
    id: "module-registration",
    reason: "Module registration has one shape, so each module is in `ModuleMap` and has one instance.",
};

const BASE: &str = "Module";
const REGISTER: &str = "registerModule";
const MODULE_MAP: &str = "ModuleMap";
const PACKAGE: &str = "ian-framework-fe";

pub(crate) const TS_RULE: TsRule = TsRule::source(check);

pub fn check(file: &TsFile) -> Vec<Diagnostic> {
    let place = Place::new(file.path, file.srcs);
    if !place.is_file("module/index.ts") {
        return Vec::new();
    }
    let mut report = RuleReport::new(file.path, file.source, RULE);
    let mut has_module_map = false;
    let mut modules = Vec::new();
    for (statement, node) in file.children(0) {
        match node.kind {
            Kind::Import { from, is_type } => {
                if let Some(module) = check_index_import(&mut report, file, statement, from, is_type) {
                    modules.push(module);
                }
            }
            Kind::ExpressionStatement { expression } if is_register_call(file, expression) => {}
            Kind::ModuleDeclaration { name: PACKAGE, is_declare: true } if is_module_map(file, statement) => has_module_map = true,
            _ => report.at_offset(
                node.span.start,
                "`module/index.ts` has code outside the module registration shape.",
                format!("Keep only module imports, the `{MODULE_MAP}` declaration, and the `{REGISTER}` calls."),
            ),
        }
    }
    if !imports(file, PACKAGE)
        .iter()
        .any(|(imported, _)| *imported == REGISTER)
    {
        report.at_offset(
            0,
            format!("The module index does not import `{REGISTER}` from `{PACKAGE}`."),
            format!("Import `{REGISTER}` from `{PACKAGE}`."),
        );
    }
    if !has_module_map {
        report.at_offset(
            0,
            format!("The module index does not declare `{MODULE_MAP}` in `{PACKAGE}`."),
            format!("Declare module `{PACKAGE}` with interface `{MODULE_MAP}`."),
        );
    }
    for module in modules {
        if !file.children(0).any(|(_, statement)| {
            is_module_registration(file, &statement.kind, &module.class, &module.key)
        }) {
            report.at_offset(
                module.offset,
                format!("The module index does not register `{}`.", module.class),
                format!(
                    "Call `{REGISTER}(\"{}\", new {}());`.",
                    module.key, module.class
                ),
            );
        }
    }
    report.finish()
}

struct ModuleImport {
    class: String,
    key: String,
    offset: u32,
}

fn check_index_import(
    report: &mut RuleReport<'_>,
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
    let offset = file.span(import).start;
    if let Some(folder) = module_folder(from) {
        let class = format!("{}{BASE}", pascal_case(folder));
        if is_single(&class) {
            return Some(ModuleImport {
                class,
                key: camel_case(folder),
                offset,
            });
        }
    }
    report.at_offset(
        offset,
        format!("The module index import `{from}` is not `{REGISTER}` or a module class."),
        format!("Import only `{REGISTER}` from `{PACKAGE}` and one module class from each module folder."),
    );
    None
}

/// The imported name, the local name, and if it has `type`, when the import is only one `{x}`.
fn single_import<'a>(file: &TsFile<'a>, import: NodeIndex) -> Option<(&'a str, &'a str, bool)> {
    let mut names = file.children(import).filter(|(_, child)| {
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
    let Kind::Call { callee, .. } = file.kind(expression) else {
        return false;
    };
    file.identifier_name(*callee) == Some(REGISTER)
}

fn is_module_registration(file: &TsFile, statement: &Kind, class: &str, key: &str) -> bool {
    let Kind::ExpressionStatement { expression } = statement else {
        return false;
    };
    let Kind::Call { callee, arguments } = file.kind(*expression) else {
        return false;
    };
    let [name, new] = arguments[..] else {
        return false;
    };
    let Kind::New {
        callee: module,
        arguments: new_arguments,
    } = file.kind(new)
    else {
        return false;
    };
    file.identifier_name(*callee) == Some(REGISTER)
        && matches!(file.kind(name), Kind::String { value } if *value == key)
        && file.identifier_name(*module) == Some(class)
        && new_arguments.is_empty()
}

/// The block of the module declaration at `module` has only the interface `ModuleMap`.
fn is_module_map(file: &TsFile, module: NodeIndex) -> bool {
    let Some((block, _)) = file
        .children(module)
        .find(|(_, child)| matches!(child.kind, Kind::ModuleBlock))
    else {
        return false;
    };
    let mut statements = file.children(block);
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
