use crate::file::ts::declared::Declared;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::NodeIndex;
use crate::file::ts::source::TsFile;

pub(crate) enum Constant<'a> {
    Absent,
    Untyped(u32),
    Typed(u32, &'a str),
}

/// The imported name and the local name of each `{x as y}` in the imports from `specifier`.
pub(crate) fn imports<'a>(file: &TsFile<'a>, specifier: &str) -> Vec<(&'a str, &'a str)> {
    let mut names = Vec::new();
    for (import, node) in file.children(0) {
        if !matches!(node.kind, Kind::Import { from, .. } if from == specifier) {
            continue;
        }
        for (_, item) in file.children(import) {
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

/// The top-level constant `name`, with the name of its type. The type of an arrow function is its return type.
pub(crate) fn constant<'a>(file: &TsFile<'a>, name: &str) -> Constant<'a> {
    for (variables, _, _) in file.declarations() {
        if !matches!(file.kind(variables), Kind::Variables { is_const: true, .. }) {
            continue;
        }
        for (declarator, node) in file.children(variables) {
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
            let annotation = match init.map(|init| file.kind(init)) {
                Some(Kind::Function(function)) if function.is_arrow => function.return_type,
                _ => *type_annotation,
            };
            let offset = file.span(declarator).start;
            return match annotation.and_then(|annotation| plain_type_name(file, annotation)) {
                Some(name) => Constant::Typed(offset, name),
                None => Constant::Untyped(offset),
            };
        }
    }
    Constant::Absent
}

/// The name of the type at `index`, when it is a plain name: `Type` and `Type<T>`, and not `A.Type`.
pub(crate) fn plain_type_name<'a>(file: &TsFile<'a>, index: NodeIndex) -> Option<&'a str> {
    let Kind::TypeReference { name } = file.kind(index) else {
        return None;
    };
    (!name.contains('.')).then_some(*name)
}

/// The declaration of the top-level statement at `index`, and if it is exported with `export`.
pub(crate) fn declaration(file: &TsFile, index: NodeIndex) -> (NodeIndex, bool) {
    if matches!(file.kind(index), Kind::Export)
        && let Some((declaration, _)) = file.children(index).next()
    {
        (declaration, true)
    } else {
        (index, false)
    }
}

/// The path and its offset of each import, each export with `from`, and each `import("./x")`.
pub(crate) fn module_paths<'a>(file: &TsFile<'a>, with_types: bool) -> Vec<(&'a str, u32)> {
    let mut paths = Vec::new();
    for (index, node) in file.nodes.iter().enumerate() {
        let literal = match node.kind {
            Kind::Import { is_type, .. }
            | Kind::ExportNames {
                from: Some(_),
                is_type,
            }
            | Kind::ExportAll { is_type, .. }
                if with_types || !is_type =>
            {
                file.children(index)
                    .filter(|(_, child)| matches!(child.kind, Kind::String { .. }))
                    .last()
                    .map(|(literal, _)| literal)
            }
            Kind::DynamicImport { source } => Some(source),
            _ => None,
        };
        if let Some(literal) = literal
            && let Kind::String { value } = file.kind(literal)
        {
            paths.push((*value, file.span(literal).start));
        }
    }
    paths
}
