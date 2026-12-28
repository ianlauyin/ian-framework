use std::collections::BTreeMap;
use std::path::Path;
use std::path::PathBuf;

use syn::Fields;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::File;
use ian_lint_core::file::rs::derive::derives;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

use crate::file::path::FePathExt as _;
use crate::file::path::PathExt;
use crate::file::rs::RsFileExt as _;
use crate::file::rs::TypeItem;
use crate::file::rs::serde::serde_tag_fields;
use crate::file::type_sync::DifferenceKind;
use crate::file::type_sync::TypeSync;

pub const RULE: Rule = Rule {
    id: "view-sync",
    reason: Some(
        "The view files of the frontend have the paths of the views of the backend. Thus a reader finds the backend view of a type by its path. The compiler cannot compare the two sides, so a field that does not agree is an error at run time.",
    ),
};

pub fn diagnose(frontend: &FileTree, backend: &FileTree) -> Vec<Diagnostic> {
    let ts_folder = Path::new("src/util/ajax/view");
    let rs_folder = Path::new("src/view");
    // A backend with no views has nothing to compare.
    if !backend.files_below(rs_folder).into_iter().any(PathExt::is_source) {
        return Vec::new();
    }

    let mut diagnostics = Vec::new();
    // The view file of each backend view.
    let mut view_pairs = BTreeMap::new();
    for path in view_files(frontend, ts_folder, "ts") {
        let Ok(view) = path.strip_prefix(ts_folder) else { continue };
        let rs_path = rs_folder.join(view.rust_path());
        if !backend.has_file(&rs_path) {
            let problem = format!("The view file has no backend view `{}`.", rs_path.display());
            let fix = "Give the file the path of a backend view, or remove it.";
            diagnostics.push(Diagnostic::ian_lint(path, 1, 1, RULE, problem, fix));
        }
        view_pairs.insert(rs_path, path);
    }
    for path in view_files(backend, rs_folder, "rs") {
        if view_pairs.contains_key(path) {
            continue;
        }
        let Ok(view) = path.strip_prefix(rs_folder) else { continue };
        let ts_path = ts_folder.join(ajax_path(view));
        let problem = format!("The frontend has no file `{}` for the backend view `{}`.", ts_path.display(), path.display());
        let fix = "Add the file with the types of the backend view.";
        diagnostics.push(Diagnostic::ian_lint(ts_folder, 1, 1, RULE, problem, fix));
    }
    diagnostics.extend(diagnose_types(frontend, backend, &view_pairs));
    diagnostics
}

/// Each struct and each enum of a view agrees with its interface or its enum in the view file.
fn diagnose_types(frontend: &FileTree, backend: &FileTree, view_pairs: &BTreeMap<PathBuf, &Path>) -> Vec<Diagnostic> {
    let serde_tag_fields = serde_tag_fields(backend);
    let mut diagnostics = Vec::new();
    for (rs_path, ts_path) in view_pairs {
        let (Some(rs), Some(ts)) = (backend.get(rs_path).and_then(File::rs), frontend.get(ts_path).and_then(File::ts)) else {
            continue;
        };
        let sync = TypeSync {
            ts_path,
            ts,
            rs,
            serde_tag_fields: &serde_tag_fields,
        };
        let rs_file = rs_path.display();
        for item in rs.types().filter(|item| derives(item.attrs(), "Serialize")) {
            let name = item.ident();
            let is_struct = match item {
                TypeItem::Struct(item) if matches!(item.fields, Fields::Named(_)) => true,
                TypeItem::Enum(_) if item.is_unit_enum() => false,
                TypeItem::Struct(_) | TypeItem::Enum(_) => continue,
            };
            let Some(differences) = ts.declarations().find_map(|(_, declaration)| sync.compare(declaration, item)) else {
                if is_struct {
                    let problem = format!("The file has no interface `{name}` for the struct in the backend file `{rs_file}`.");
                    let fix = "Add the interface with the fields of the backend struct.";
                    diagnostics.push(Diagnostic::ian_lint(ts_path, 1, 1, RULE, problem, fix));
                } else {
                    let problem = format!("The file has no enum `{name}` for the enum in the backend file `{rs_file}`.");
                    let fix = "Add the enum with the values of the backend enum.";
                    diagnostics.push(Diagnostic::ian_lint(ts_path, 1, 1, RULE, problem, fix));
                }
                continue;
            };
            for difference in differences {
                let (line, column) = (difference.line, difference.column);
                match difference.kind {
                    DifferenceKind::OnlyInBackend(member) => {
                        let problem = format!("The type `{name}` does not have `{member}` of the backend file `{rs_file}`.");
                        let fix = format!("Add `{member}` to the type.");
                        diagnostics.push(Diagnostic::ian_lint(ts_path, line, column, RULE, problem, fix));
                    }
                    DifferenceKind::OnlyInFrontend(member) => {
                        let problem = format!("`{member}` of the type `{name}` is not in the backend file `{rs_file}`.");
                        let fix = format!("Remove `{member}`, or add it to the backend type.");
                        diagnostics.push(Diagnostic::ian_lint(ts_path, line, column, RULE, problem, fix));
                    }
                    DifferenceKind::FieldType { field, actual, expected } => {
                        let problem = format!("The field `{field}` of `{name}` has the type `{actual}`, but the backend file `{rs_file}` gives `{expected}`.");
                        let fix = format!("Write `{field}: {expected}`.");
                        diagnostics.push(Diagnostic::ian_lint(ts_path, line, column, RULE, problem, fix));
                    }
                    DifferenceKind::NoSharedType { field, name: shared } => {
                        let problem = format!("The type `{shared}` of the field `{field}` is not imported from `util/ajax/shared-type`.");
                        let fix = format!("Put `{shared}` in `util/ajax/shared-type.ts`, and import it from there.");
                        diagnostics.push(Diagnostic::ian_lint(ts_path, line, column, RULE, problem, fix));
                    }
                }
            }
        }
    }
    diagnostics
}

/// The view files in a folder. A file with a folder of the same name adjacent to it is a module file, and not a view.
fn view_files<'a>(files: &'a FileTree, folder: &Path, extension: &str) -> Vec<&'a Path> {
    let mut paths = files.files_below(folder);
    paths.retain(|path| {
        let has_extension = path.extension().is_some_and(|found| found == extension);
        // A folder with only other files, such as images, does not make a module file.
        let is_module_file = files.files_below(&path.with_extension("")).into_iter().any(PathExt::is_source);
        has_extension && path.is_source() && !is_module_file
    });
    paths
}

/// `team/client-view.ts` for the Rust file `team/client_view.rs`.
fn ajax_path(rust_path: &Path) -> PathBuf {
    PathBuf::from(rust_path.to_string_lossy().replace('_', "-")).with_extension("ts")
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::path::PathBuf;

    use ian_lint_core::file::File;
    use ian_lint_core::file_tree::FileTree;

    use super::ajax_path;
    use super::view_files;

    #[test]
    fn ajax_path_is_kebab_case() {
        assert_eq!(ajax_path(Path::new("my_team/client_view.rs")), Path::new("my-team/client-view.ts"));
    }

    #[test]
    fn view_files_does_not_have_a_module_file() {
        let paths = ["src/view/a.rs", "src/view/a/b.rs", "src/view/c.rs", "src/view/c/d.png", "src/view/e.md"];
        let files = FileTree {
            files: paths.iter().map(|path| (PathBuf::from(path), File::Other.into())).collect(),
        };
        assert_eq!(view_files(&files, Path::new("src/view"), "rs"), [Path::new("src/view/a/b.rs"), Path::new("src/view/c.rs")]);
    }
}
