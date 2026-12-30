use std::collections::BTreeMap;
use std::path::Path;

use oxc_ast::ast::Declaration;
use oxc_span::GetSpan as _;
use syn::Ident;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::File;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file::rs::derive::derives;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

use crate::file::path::FePathExt as _;
use crate::file::path::PathExt as _;
use crate::file::rs::RsFileExt as _;
use crate::file::rs::TypeItem;
use crate::file::type_sync::BE_SHARED_TYPE;
use crate::file::type_sync::DifferenceKind;
use crate::file::type_sync::FE_SHARED_TYPE;
use crate::file::type_sync::TagField;
use crate::file::type_sync::TypeSync;
use crate::file::type_sync::shared_type_import;
use crate::file::type_sync::tag_fields;

pub const RULE: Rule = Rule {
    id: "shared-type-sync",
    reason: Some(
        "The folder `shared-type` of the frontend has the files and the types of the folder `shared_type` of the backend. Thus a reader finds a type by its path. The compiler cannot compare the two sides, so a type that does not agree is an error at run time.",
    ),
};

/// The two folders have the same files, and the two files of a pair have the same types.
pub fn diagnose(frontend: &FileTree, backend: &FileTree) -> Vec<Diagnostic> {
    let ts_folder = Path::new(FE_SHARED_TYPE);
    let rs_folder = Path::new(BE_SHARED_TYPE);
    let rs_files: BTreeMap<&Path, &RsFile> = backend
        .files_below(rs_folder)
        .into_iter()
        .filter_map(|path| Some((path, backend.get(path).and_then(File::rs)?)))
        .collect();
    let enums = rs_files
        .values()
        .flat_map(|rs| rs.types())
        .filter_map(|item| if let TypeItem::Enum(item) = item { Some(item) } else { None });
    let tags: BTreeMap<_, _> = enums.flat_map(tag_fields).collect();

    let mut diagnostics = Vec::new();
    let mut paired = Vec::new();
    for ts_path in frontend.files_below(ts_folder) {
        let (Some(ts), Ok(path_in_folder)) = (frontend.get(ts_path).and_then(File::ts), ts_path.strip_prefix(ts_folder)) else {
            continue;
        };
        if !ts_path.is_source() {
            continue;
        }
        let rs_path = rs_folder.join(path_in_folder.rust_path());
        let Some(rs) = rs_files.get(rs_path.as_path()) else {
            let problem = format!("The file has no backend file `{}`.", rs_path.display());
            let fix = "Give the file the path of its backend file, or remove it.";
            diagnostics.push(Diagnostic::ian_lint(ts_path, 1, 1, RULE, problem, fix));
            continue;
        };
        let sync = TypeSync { ts_path, ts, rs };
        diagnostics.extend(diagnose_types(&sync, &rs_path, &tags));
        diagnostics.extend(diagnose_missing_types(ts_path, ts, rs, &rs_path));
        paired.push(rs_path);
    }
    for (rs_path, rs) in rs_files {
        // A module file with no types has no pair.
        if paired.iter().any(|path| path == rs_path) || json_types(rs).next().is_none() {
            continue;
        }
        let Some(import) = shared_type_import(rs_path) else { continue };
        let problem = format!("The frontend has no file `src/{import}.ts` for the backend file `{}`.", rs_path.display());
        let fix = "Add the file with the types of the backend file.";
        diagnostics.push(Diagnostic::ian_lint(ts_folder, 1, 1, RULE, problem, fix));
    }
    diagnostics
}

/// Each type of the frontend file agrees with the type of the same name in the backend file, or with the tag of an enum there.
fn diagnose_types(sync: &TypeSync, rs_path: &Path, tags: &BTreeMap<&'static Ident, TagField>) -> Vec<Diagnostic> {
    let (path, ts) = (sync.ts_path, sync.ts);
    let rs_file = rs_path.display();
    let mut diagnostics = Vec::new();
    for (_, declaration) in ts.declarations() {
        let is_alias = matches!(declaration, Declaration::TSTypeAliasDeclaration(_));
        if !is_alias && !matches!(declaration, Declaration::TSInterfaceDeclaration(_) | Declaration::TSEnumDeclaration(_)) {
            continue;
        }
        let Some(id) = declaration.id() else { continue };
        let name = id.name.as_str();
        let item = sync.rs.find_type(name);
        // The union of an enum with data is not compared.
        if is_alias && item.is_some_and(|item| matches!(item, TypeItem::Enum(_)) && !item.is_unit_enum()) {
            continue;
        }
        let differences = item.and_then(|item| sync.compare(declaration, item, tags.get(item.ident()))).or_else(|| sync.compare_tag(declaration));
        let Some(differences) = differences else {
            let (line, column) = ts.position(declaration.span().start);
            let problem = format!("The backend file `{rs_file}` has no type of this kind with the name `{name}`.");
            let fix = "Write an interface for a struct, an `enum` for an enum with only values, and a type alias for an enum with data, each with the name of the backend type. For the values of a tag, use the name of the backend enum and the name of the tag: `PaymentTermType` for the tag `type` of `PaymentTerm`.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
            continue;
        };
        for difference in differences {
            let (line, column) = (difference.line, difference.column);
            match difference.kind {
                DifferenceKind::OnlyInBackend(member) => {
                    let problem = format!("The type `{name}` does not have `{member}` of the backend file `{rs_file}`.");
                    let fix = format!("Add `{member}` to the type.");
                    diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
                }
                DifferenceKind::OnlyInFrontend(member) => {
                    let problem = format!("`{member}` of the type `{name}` is not in the backend file `{rs_file}`.");
                    let fix = format!("Remove `{member}`, or add it to the backend type.");
                    diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
                }
                DifferenceKind::FieldType { field, actual, expected } => {
                    let problem = format!("The field `{field}` of `{name}` has the type `{actual}`, but the backend file `{rs_file}` gives `{expected}`.");
                    let fix = format!("Write `{field}: {expected}`.");
                    diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
                }
                DifferenceKind::Generic { field, name: custom } => {
                    let problem = format!("The backend type `{custom}` of the field `{field}` is generic.");
                    let fix = format!("Write a struct with no type parameter in place of `{custom}`.");
                    diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
                }
                DifferenceKind::NotShared { field, name: custom } => {
                    let problem = format!("The backend type `{custom}` of the field `{field}` is not in `{BE_SHARED_TYPE}`.");
                    let fix = format!("Move `{custom}` to a file in `{BE_SHARED_TYPE}` of the backend, and add it to the frontend file with the same path.");
                    diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
                }
                DifferenceKind::NotImported { field, name: custom, import } => {
                    let problem = format!("The type `{custom}` of the field `{field}` is not imported from `{import}`.");
                    let fix = format!("Import `{custom}` from `{import}`.");
                    diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
                }
            }
        }
    }
    diagnostics
}

/// Each type with JSON in the backend file has a type with the same name in the frontend file.
fn diagnose_missing_types(ts_path: &Path, ts: &TsFile, rs: &RsFile, rs_path: &Path) -> Vec<Diagnostic> {
    let names: Vec<_> = ts.declarations().filter_map(|(_, declaration)| declaration.id()).map(|id| id.name.as_str()).collect();
    let missing = json_types(rs).map(TypeItem::ident).filter(|ident| !names.iter().any(|name| **ident == **name));
    let diagnostics = missing.map(|ident| {
        let problem = format!("The file has no type `{ident}` of the backend file `{}`.", rs_path.display());
        let fix = format!("Add `{ident}` with the fields or the values of the backend type.");
        Diagnostic::ian_lint(ts_path, 1, 1, RULE, problem, fix)
    });
    diagnostics.collect()
}

fn json_types(rs: &RsFile) -> impl Iterator<Item = TypeItem> {
    rs.types().filter(|item| derives(item.attrs(), "Serialize") || derives(item.attrs(), "Deserialize"))
}
