// The type `{name}` is in the `index.ts` of a module.
// Move the type to `type.ts`.
// The module has no exported class `{Module}Module` that extends `Module`.
// Write the module as `export class {Module}Module extends Module<{Module}Store>`.
// The module does not import `Module` from `ian-framework-fe`.
// Import `Module` from `ian-framework-fe`.
// The module has no constant `initialStore`.
// Declare `const initialStore` with the store type from `./type`.
// The type of `initialStore` does not come from `./type`.
// Give `initialStore` the store type from `./type`.
// The `index.ts` of a module has code that is not `initialStore` or the module class.
// Keep only `initialStore` and the module class in the file.
// Why a lint rule: Each module has the same shape, and only a page or a module gets the module, through `this.modules`.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::ts::TsFile;
use crate::file::ts::declared::Declared;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::Node;
use crate::file::ts::node::NodeIndex;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "module-shape",
    reason: "Each module has the same shape, and only a page or a module gets the module, through `this.modules`.",
};

const BASE: &str = "Module";
const PACKAGE: &str = "ian-framework-fe";
const INITIAL: &str = "initialStore";
const TYPES: &str = "./type";

pub fn diagnose(path: &Path, file: &TsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let place = Place::new(path, srcs);
    let ["module", folder, "index.ts"] = place.parts()[..] else {
        return Vec::new();
    };
    let class = format!("{}{BASE}", pascal_case(folder));
    let mut diagnostics = Vec::new();
    if !imports(file, PACKAGE)
        .iter()
        .any(|(imported, local)| *imported == BASE && *local == BASE)
    {
        diagnostics.push(Diagnostic::new(
            path,
            1,
            1,
            RULE,
            format!("The module does not import `{BASE}` from `{PACKAGE}`."),
            format!("Import `{BASE}` from `{PACKAGE}`."),
        ));
    }
    match constant(file, INITIAL) {
        Constant::Absent => diagnostics.push(Diagnostic::new(
            path,
            1,
            1,
            RULE,
            format!("The module has no constant `{INITIAL}`."),
            format!("Declare `const {INITIAL}` with the store type from `{TYPES}`."),
        )),
        Constant::Untyped(declarator) => {
            report_type(&mut diagnostics, path, &file.nodes[declarator]);
        }
        Constant::Typed(declarator, name) => {
            if !imports(file, TYPES).iter().any(|(_, local)| *local == name) {
                report_type(&mut diagnostics, path, &file.nodes[declarator]);
            }
        }
    }
    let has_class =
        children(file, 0).any(|(statement, _)| is_module_class(file, statement, &class));
    for (statement, node) in children(file, 0) {
        if matches!(node.kind, Kind::Import { .. }) {
            continue;
        }
        let (declared, _) = declaration(file, statement);
        if let Kind::TypeDeclaration { name, .. } = &file.nodes[declared].kind {
            diagnostics.push(Diagnostic::new(
                path,
                node.line,
                node.column,
                RULE,
                format!("The type `{name}` is in the `index.ts` of a module."),
                "Move the type to `type.ts`.",
            ));
            continue;
        }
        if is_module_class(file, statement, &class) || is_initial_store(file, declared) {
            continue;
        }
        if !has_class && matches!(&file.nodes[declared].kind, Kind::Class { .. }) {
            continue;
        }
        diagnostics.push(Diagnostic::new(
            path,
            node.line,
            node.column,
            RULE,
            format!(
                "The `index.ts` of a module has code that is not `{INITIAL}` or the module class."
            ),
            format!("Keep only `{INITIAL}` and the module class in the file."),
        ));
    }
    if !has_class {
        diagnostics.push(Diagnostic::new(
            path,
            1,
            1,
            RULE,
            format!("The module has no exported class `{class}` that extends `{BASE}`."),
            format!(
                "Write the module as `export class {class} extends {BASE}<{}Store>`.",
                pascal_case(folder)
            ),
        ));
    }
    diagnostics
}

fn report_type(diagnostics: &mut Vec<Diagnostic>, path: &Path, declarator: &Node) {
    diagnostics.push(Diagnostic::new(
        path,
        declarator.line,
        declarator.column,
        RULE,
        format!("The type of `{INITIAL}` does not come from `{TYPES}`."),
        format!("Give `{INITIAL}` the store type from `{TYPES}`."),
    ));
}

fn is_module_class(file: &TsFile, statement: NodeIndex, name: &str) -> bool {
    let (class, exported) = declaration(file, statement);
    exported
        && matches!(&file.nodes[class].kind, Kind::Class { name: Some(found), extends: Some(BASE), .. } if *found == name)
}

fn is_initial_store(file: &TsFile, variables: NodeIndex) -> bool {
    if !matches!(
        &file.nodes[variables].kind,
        Kind::Variables { is_const: true, .. }
    ) {
        return false;
    }
    let mut declarators = children(file, variables)
        .filter(|(_, child)| matches!(child.kind, Kind::Declarator { .. }));
    matches!(
        (declarators.next(), declarators.next()),
        (Some((_, declarator)), None) if matches!(&declarator.kind, Kind::Declarator { declared: Declared::Name(name), .. } if name.text == INITIAL)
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

/// The top-level declarations, and if each is exported with `export`.
fn declarations<'f, 'a>(
    file: &'f TsFile<'a>,
) -> impl Iterator<Item = (NodeIndex, &'f Node<'a>, bool)> {
    children(file, 0).filter_map(move |(index, node)| {
        if matches!(node.kind, Kind::Export) {
            children(file, index)
                .next()
                .map(|(declaration, exported)| (declaration, exported, true))
        } else {
            Some((index, node, false))
        }
    })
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

enum Constant<'a> {
    Absent,
    Untyped(NodeIndex),
    Typed(NodeIndex, &'a str),
}

/// The declarator of the top-level constant `name`, with the name of its type. The type of an arrow function is its
/// return type.
fn constant<'a>(file: &TsFile<'a>, name: &str) -> Constant<'a> {
    for (variables, node, _) in declarations(file) {
        if !matches!(node.kind, Kind::Variables { is_const: true, .. }) {
            continue;
        }
        for (declarator, node) in children(file, variables) {
            let Kind::Declarator {
                declared: Declared::Name(declared),
                type_annotation,
                init,
            } = &node.kind
            else {
                continue;
            };
            if declared.text != name {
                continue;
            }
            let annotation = match init.map(|init| &file.nodes[init].kind) {
                Some(Kind::Function(function)) if function.is_arrow => function.return_type,
                _ => *type_annotation,
            };
            // A type is a plain name: `Type` and `Type<T>`, and not `A.Type`.
            return match annotation.map(|annotation| &file.nodes[annotation].kind) {
                Some(Kind::TypeReference { name }) if !name.contains('.') => {
                    Constant::Typed(declarator, name)
                }
                _ => Constant::Untyped(declarator),
            };
        }
    }
    Constant::Absent
}

/// The declaration of the top-level statement at `index`, and if it is exported with `export`.
fn declaration(file: &TsFile, index: NodeIndex) -> (NodeIndex, bool) {
    if matches!(file.nodes[index].kind, Kind::Export)
        && let Some((declaration, _)) = children(file, index).next()
    {
        (declaration, true)
    } else {
        (index, false)
    }
}
