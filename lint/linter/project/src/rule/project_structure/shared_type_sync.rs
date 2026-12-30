use std::path::Path;

use oxc_ast::ast::Declaration;
use oxc_span::GetSpan as _;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::File;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

use crate::file::rs::RsFileExt as _;
use crate::file::rs::serde::serde_tag_fields;
use crate::file::type_sync::DifferenceKind;
use crate::file::type_sync::TypeSync;

pub const RULE: Rule = Rule {
    id: "shared-type-sync",
    reason: Some("The shared types of the frontend are the JSON of backend types. The compiler cannot compare the two sides, so a field or a value that is only on one side is an error at run time."),
};

/// Each interface and each enum in `shared-type.ts` agrees with the backend type of the same name, or with the tag of a backend enum.
pub fn diagnose(frontend: &FileTree, backend: &FileTree) -> Vec<Diagnostic> {
    let path = Path::new("src/util/ajax/shared-type.ts");
    let Some(ts) = frontend.get(path).and_then(File::ts) else { return Vec::new() };
    let serde_tag_fields = serde_tag_fields(backend);
    let mut diagnostics = Vec::new();
    for (_, declaration) in ts.declarations() {
        let is_interface = matches!(declaration, Declaration::TSInterfaceDeclaration(_));
        let is_enum = matches!(declaration, Declaration::TSEnumDeclaration(_));
        if !is_interface && !is_enum {
            continue;
        }
        let Some(id) = declaration.id() else { continue };
        let name = id.name.as_str();
        let mut backend_types = backend.files_below(Path::new("src")).into_iter().filter_map(|rs_path| {
            let rs = backend.get(rs_path)?.rs()?;
            let sync = TypeSync {
                ts_path: path,
                ts,
                rs,
                serde_tag_fields: &serde_tag_fields,
            };
            let differences = rs.find_type(name).and_then(|item| sync.compare(declaration, item));
            Some((rs_path, differences.or_else(|| sync.compare_tag(declaration))?))
        });
        let Some((rs_path, differences)) = backend_types.next() else {
            let (line, column) = ts.position(declaration.span().start);
            if is_interface {
                let problem = format!("The backend has no struct `{name}`.");
                let fix = "Give the type the name of its backend type, or remove it.";
                diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
            } else {
                let problem = format!("The backend has no enum `{name}`.");
                let fix = "Give the type the name of its backend type, or remove it. For the values of a tag, use the name of the backend enum and the name of the tag: `PaymentTermType` for the tag `type` of `PaymentTerm`.";
                diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
            }
            continue;
        };
        if let Some((second_path, _)) = backend_types.next() {
            let (line, column) = ts.position(declaration.span().start);
            let problem = format!("The backend files `{}` and `{}` have a type with the name `{name}`.", rs_path.display(), second_path.display());
            let fix = "Give each backend type a different name.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
            continue;
        }
        let rs_file = rs_path.display();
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
                DifferenceKind::NoSharedType { field, name: shared } => {
                    let problem = format!("The type `{shared}` of the field `{field}` is not declared in this file.");
                    let fix = format!("Add `{shared}` to this file.");
                    diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
                }
            }
        }
    }
    diagnostics
}
