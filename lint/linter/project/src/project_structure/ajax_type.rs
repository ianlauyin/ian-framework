use std::path::Path;

use oxc_ast::ast::Declaration;
use oxc_ast::ast::Statement;
use syn::Item;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::File;
use ian_lint_core::file::path::PathExt as _;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::lint_ignore::filter_diagnostics;
use ian_lint_core::lint::rule::Rule;

use crate::project_structure::source::has_source;
use crate::project_structure::source::is_source;

pub const RULE: Rule = Rule {
    id: "ajax-type",
    reason: Some("A service file has only the request and response types of its handler file, with the same names."),
};

pub fn diagnose(frontend: &FileTree, backend: &FileTree) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let router = Path::new("src/router/api");
    let api = Path::new("src/util/ajax/api");
    for ts_path in frontend.files_below(api) {
        let Some(File::Ts { ts }) = frontend.get(ts_path) else { continue };
        let Ok(relative) = ts_path.strip_prefix(api) else { continue };
        if !is_source(ts_path) || !ts_path.name().is_some_and(|name| name.ends_with(".ts")) {
            continue;
        }
        // `ajax-tree` reports a service file with no handler file.
        let Some((rs_path, rs)) = relative.ancestors().find_map(|place| {
            // A file with a folder of the same name adjacent to it is a module file.
            if has_source(backend, &router.join(place.with_extension(""))) {
                return None;
            }
            let rs_path = router.join(place.with_extension("rs"));
            let File::Rs { rs, .. } = backend.get(&rs_path)? else { return None };
            Some((Path::new("backend").join(rs_path), rs))
        }) else {
            continue;
        };
        let types: Vec<String> = rs
            .items()
            .iter()
            .filter_map(|item| {
                if let Item::Struct(item) = item {
                    Some(item.ident.to_string())
                } else if let Item::Enum(item) = item {
                    Some(item.ident.to_string())
                } else {
                    None
                }
            })
            .collect();
        let mut found = Vec::new();
        for statement in &ts.semantic.nodes().program().body {
            let Statement::ExportDeclaration(export) = statement else { continue };
            let id = if let Declaration::TSTypeAliasDeclaration(alias) = &export.declaration {
                &alias.id
            } else if let Declaration::TSInterfaceDeclaration(interface) = &export.declaration {
                &interface.id
            } else if let Declaration::TSEnumDeclaration(declaration) = &export.declaration {
                &declaration.id
            } else {
                continue;
            };
            let name = id.name.as_str();
            if !types.iter().any(|item| item == name) {
                let (line, column) = ts.position(export.span.start);
                found.push(Diagnostic::ian_lint(
                    ts_path,
                    line,
                    column,
                    RULE,
                    format!("The type `{name}` is not a struct or an enum in `{}`.", rs_path.display()),
                    "Give the type the name of the struct or the enum of the handler file, or move it out of the service file.",
                ));
            }
        }
        diagnostics.extend(filter_diagnostics(found, ts.semantic.source_text()));
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use ian_lint_core::file::File;

    use super::diagnose;

    use crate::project_structure::tests::check;
    use crate::tests::tree_of;

    const HANDLERS: &str = "struct ClientFormRequest {}\nenum ClientKind { One }\nstruct Other;\n";

    fn problems(service: &str) -> Vec<(u32, String)> {
        let files = [("src/util/ajax/api/client.ts", service), ("backend/src/router/api/client.rs", HANDLERS)];
        let found = check(diagnose, &tree_of(&files));
        found.into_iter().map(|item| (item.line, item.problem)).collect()
    }

    #[test]
    fn a_type_of_the_handler_file_passes() {
        let service = "export interface ClientFormRequest {}\nexport enum ClientKind { One = \"one\" }\nexport type Other = string;\ninterface Local {}\n";
        assert!(problems(service).is_empty());
    }

    #[test]
    fn a_type_that_the_handler_file_does_not_have_fails() {
        let service = "export interface ClientRequest {}\nexport enum Kind { One = \"one\" }\nexport type Id = string;\n";
        assert_eq!(
            problems(service),
            [
                (1, "The type `ClientRequest` is not a struct or an enum in `backend/src/router/api/client.rs`.".to_owned()),
                (2, "The type `Kind` is not a struct or an enum in `backend/src/router/api/client.rs`.".to_owned()),
                (3, "The type `Id` is not a struct or an enum in `backend/src/router/api/client.rs`.".to_owned()),
            ]
        );
    }

    #[test]
    fn an_ignore_comment_stops_the_rule_and_the_diagnostic_is_at_the_export() {
        let service = "// ian-lint-ignore --rule ajax-type: the type comes later\nexport type Id = string;\n  export interface ClientRequest {}\n";
        let files = [("src/util/ajax/api/client.ts", service), ("backend/src/router/api/client.rs", HANDLERS)];
        let found = check(diagnose, &tree_of(&files));
        let places: Vec<_> = found.iter().map(|item| (item.path.to_str(), item.line, item.column)).collect();
        assert_eq!(places, [(Some("src/util/ajax/api/client.ts"), 3, 3)]);
    }

    #[test]
    fn the_handler_file_has_the_path_of_the_service_file_or_of_its_folder() {
        let service = "export type None = string;\n";
        let mut files = tree_of(&[
            ("src/util/ajax/api/client/policy/list.ts", service),
            ("src/util/ajax/api/client/global.d.ts", service),
            ("src/util/ajax/api/client/Form.tsx", service),
            ("src/util/ajax/api/account/other.ts", service),
            ("backend/src/router/api/client.rs", ""),
            ("backend/src/router/api/account.rs", ""),
            ("backend/src/router/api/account/login.rs", ""),
        ]);
        files.files.insert(Path::new("backend/src/router/api/client/README.md").to_path_buf(), File::Other.into());
        let found: Vec<_> = check(diagnose, &files).into_iter().map(|item| (item.path, item.problem)).collect();
        assert_eq!(
            found,
            [(
                Path::new("src/util/ajax/api/client/policy/list.ts").to_path_buf(),
                "The type `None` is not a struct or an enum in `backend/src/router/api/client.rs`.".to_owned()
            )]
        );
    }
}
