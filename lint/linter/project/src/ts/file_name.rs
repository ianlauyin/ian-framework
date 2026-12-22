use std::ffi::OsStr;
use std::path::Path;

use oxc_ast::ast::{BindingIdentifier, Declaration, ExportDefaultDeclarationKind, ExportSpecifier, ImportOrExportKind, Program, Statement};

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::case::Case;
use ian_lint_core::file::path::PathExt;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "file-name",
    reason: Some("A reader finds an export by its file name."),
};

/// The structure of a project gives some of the names:
///
/// - A file below `util/ajax/api` or `util/ajax/view` has a `snake_case` name, because it has the name of a Rust file.
/// - `module-shape` gives the name of the folder of a module, and `component-folder` gives the name of the export of
///   the `index.tsx` of a page.
/// - A folder directly in `i18n` has the name of a locale, such as `zh-Hans`.
pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let parts: Vec<_> = path.iter().filter_map(OsStr::to_str).collect();
    let Some((&name, folders)) = parts.split_last() else { return Vec::new() };
    let stem = name.split('.').next().unwrap_or(name);
    if let ["src", "util", "ajax", "api" | "view", ..] = folders {
        if is_snake(stem) {
            return Vec::new();
        }
        let problem = format!("The file name `{stem}` is not `snake_case`.");
        let fix = "Give the file the name of the Rust file that it copies.";
        return vec![Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix)];
    }
    let folder = folders.last().copied().unwrap_or_default();
    let is_page_folder = folder == "Main" || folder.starts_with(|first: char| first.is_ascii_lowercase());
    let has_other_rule = match folders {
        ["src", "module" | "i18n", _] => stem == "index",
        ["src", "page", ..] => name == "index.tsx" && is_page_folder,
        _ => false,
    };
    if has_other_rule { Vec::new() } else { diagnose_export(path, file) }
}

fn is_snake(name: &str) -> bool {
    name.starts_with(|first: char| first.is_ascii_lowercase()) && name.split('_').all(|word| !word.is_empty() && word.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()))
}

fn diagnose_export(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let Some(name) = path.name() else { return Vec::new() };
    let Some((stem, _)) = name.split_once('.') else { return Vec::new() };
    let Some(folder) = path.parent().and_then(PathExt::name) else {
        return Vec::new();
    };
    let (kind, current) = if stem == "index" { ("folder", folder) } else { ("file", stem) };

    let exports = exports(file.semantic.nodes().program());
    let (expected, problem) = if let [Export::Class(export) | Export::Function(export)] = exports.as_slice() {
        ((*export).to_owned(), format!("The file exports only `{export}`, but the {kind} name is `{current}`."))
    } else if file.is_tsx
        && let Some(component) = only_component(&exports)
    {
        (component.to_owned(), format!("The file exports only one component, `{component}`, but the {kind} name is `{current}`."))
    } else {
        (
            Case::Kebab.convert(current),
            format!("The {kind} name `{current}` is not `kebab-case`, and the file does not export only one class, function or component."),
        )
    };

    if current == expected {
        return Vec::new();
    }
    let fix = format!("Rename the {kind} to `{expected}`, and update the imports.");
    vec![Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix)]
}

#[derive(PartialEq, Eq)]
enum Export<'a> {
    Class(&'a str),
    Function(&'a str),
    Other,
}

impl<'a> Export<'a> {
    fn named(id: Option<&BindingIdentifier<'a>>, kind: fn(&'a str) -> Self) -> Self {
        id.map_or(Self::Other, |id| kind(id.name.as_str()))
    }

    /// `function-form` permits `PascalCase` only for a component or a decorator.
    fn component(&self) -> Option<&'a str> {
        if let Self::Function(name) = self
            && Case::Pascal.matches(name)
        {
            Some(name)
        } else {
            None
        }
    }
}

fn only_component<'a>(exports: &[Export<'a>]) -> Option<&'a str> {
    let mut components = exports.iter().filter_map(Export::component);
    let component = components.next()?;
    components.next().is_none().then_some(component)
}

/// The exports of the file that are not types.
#[expect(clippy::wildcard_enum_match_arm, reason = "Only a few of the many syntax variants are an export with a name.")]
fn exports<'a>(program: &Program<'a>) -> Vec<Export<'a>> {
    let mut exports = Vec::new();
    for statement in &program.body {
        match statement {
            // `export *` can be more than one export.
            Statement::ExportAllDeclaration(export) if export.export_kind != ImportOrExportKind::Type => exports.extend([Export::Other, Export::Other]),
            Statement::ExportDeclaration(export) => match &export.declaration {
                Declaration::ClassDeclaration(class) => exports.push(Export::named(class.id.as_ref(), Export::Class)),
                Declaration::FunctionDeclaration(function) => exports.push(Export::named(function.id.as_ref(), Export::Function)),
                Declaration::VariableDeclaration(variables) => exports.extend(variables.declarations.iter().map(|_| Export::Other)),
                Declaration::TSEnumDeclaration(_) => exports.push(Export::Other),
                _ => {}
            },
            Statement::ExportDefaultDeclaration(export) => match &export.declaration {
                ExportDefaultDeclarationKind::ClassDeclaration(class) => exports.push(Export::named(class.id.as_ref(), Export::Class)),
                ExportDefaultDeclarationKind::FunctionDeclaration(function) => exports.push(Export::named(function.id.as_ref(), Export::Function)),
                ExportDefaultDeclarationKind::TSInterfaceDeclaration(_) => {}
                _ => exports.push(Export::Other),
            },
            Statement::ExportNamedDeclaration(export) if export.export_kind != ImportOrExportKind::Type => exports.extend(values(&export.specifiers)),
            Statement::ExportFromDeclaration(export) if export.export_kind != ImportOrExportKind::Type => exports.extend(values(&export.specifiers)),
            _ => {}
        }
    }
    // The overloads of a function are one export.
    exports.dedup_by(|a, b| a == b && matches!(a, Export::Function(_)));
    exports
}

/// `a` of `export {a, type B}`.
fn values<'a>(specifiers: &[ExportSpecifier]) -> impl Iterator<Item = Export<'a>> {
    specifiers.iter().filter(|specifier| specifier.export_kind != ImportOrExportKind::Type).map(|_| Export::Other)
}
