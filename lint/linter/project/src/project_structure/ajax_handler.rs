use std::path::Path;

use oxc_ast::ast::Declaration;
use oxc_ast::ast::Statement;
use syn::Item;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::File;
use ian_lint_core::file::case::Case;
use ian_lint_core::file::path::PathExt as _;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::lint_ignore::filter_diagnostics;
use ian_lint_core::lint::rule::Rule;

use crate::project_structure::source::has_source;
use crate::project_structure::source::is_source;

pub const RULE: Rule = Rule {
    id: "ajax-handler",
    reason: Some("The name of a call gives its handler, so the handler must be in the handler file."),
};

const SUFFIX: &str = "Ajax";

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
        let Some((place, rs_path, rs)) = relative.ancestors().find_map(|place| {
            // A file with a folder of the same name adjacent to it is a module file.
            if has_source(backend, &router.join(place.with_extension(""))) {
                return None;
            }
            let rs_path = router.join(place.with_extension("rs"));
            let File::Rs { rs, .. } = backend.get(&rs_path)? else { return None };
            Some((place.with_extension(""), Path::new("backend").join(rs_path), rs))
        }) else {
            continue;
        };
        let handler_parts: Vec<&str> = place.iter().filter_map(|part| part.to_str()).collect();
        let prefix = Case::Camel.convert(&handler_parts.join("-"));
        let handlers: Vec<String> = rs
            .items()
            .iter()
            .filter_map(|item| if let Item::Fn(function) = item { Some(function) } else { None })
            .filter(|function| function.sig.asyncness.is_some())
            .map(|function| function.sig.ident.to_string())
            .collect();
        let mut found = Vec::new();
        for statement in &ts.semantic.nodes().program().body {
            let Statement::ExportDeclaration(export) = statement else { continue };
            let Declaration::FunctionDeclaration(function) = &export.declaration else { continue };
            let Some(name) = function.id.as_ref().map(|id| id.name.as_str()) else { continue };
            // `ajax-name` reports a name with a different start or a different end.
            let Some(tail) = name.strip_prefix(prefix.as_str()).and_then(|tail| tail.strip_suffix(SUFFIX)) else {
                continue;
            };
            let handler = if tail.is_empty() {
                handler_parts.last().map_or_default(|last| last.replace('-', "_"))
            } else {
                Case::Kebab.convert(tail).replace('-', "_")
            };
            if !handlers.contains(&handler) {
                let (line, column) = ts.position(export.span.start);
                found.push(Diagnostic::ian_lint(
                    ts_path,
                    line,
                    column,
                    RULE,
                    format!("The function `{name}` has no handler `{handler}` in `{}`.", rs_path.display()),
                    "Name the function from the handler, or add the handler to the handler file.",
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

    const HANDLERS: &str = "async fn list() {}\nasync fn logo_upload() {}\nfn helper() {}\nasync fn client() {}\n";

    fn problems(files: &[(&str, &str)]) -> Vec<(u32, String)> {
        let found = check(diagnose, &tree_of(files));
        found.into_iter().map(|item| (item.line, item.problem)).collect()
    }

    #[test]
    fn a_function_with_a_handler_passes() {
        let service = "export function clientListAjax() {}\nexport function clientLogoUploadAjax() {}\nexport function clientAjax() {}\nfunction local() {}\n";
        let files = [("src/util/ajax/api/client.ts", service), ("backend/src/router/api/client.rs", HANDLERS)];
        assert!(problems(&files).is_empty());
        let nested = [
            ("src/util/ajax/api/client/logo.ts", "export function clientLogoUploadAjax() {}\n"),
            ("backend/src/router/api/client.rs", HANDLERS),
        ];
        assert!(problems(&nested).is_empty());
    }

    #[test]
    fn a_function_with_no_handler_fails() {
        let service = "\
export function clientCreateAjax() {}
export function clientHelperAjax() {}
// ian-lint-ignore --rule ajax-handler: the handler comes later
export function clientDeleteAjax() {}
export function otherAjax() {}
";
        let files = [("src/util/ajax/api/client.ts", service), ("backend/src/router/api/client.rs", HANDLERS)];
        assert_eq!(
            problems(&files),
            [
                (1, "The function `clientCreateAjax` has no handler `create` in `backend/src/router/api/client.rs`.".to_owned()),
                (2, "The function `clientHelperAjax` has no handler `helper` in `backend/src/router/api/client.rs`.".to_owned()),
            ]
        );
    }

    #[test]
    fn a_service_file_with_no_handler_file_is_not_checked() {
        let files = [("src/util/ajax/api/client.ts", "export function clientCreateAjax() {}\n"), ("backend/src/router/api/team.rs", HANDLERS)];
        assert!(problems(&files).is_empty());
    }

    #[test]
    fn the_diagnostic_is_at_the_export_of_the_function() {
        let service = "const local = 1;\n  export function clientCreateAjax() {}\nexport const clientDeleteAjax = () => {};\n";
        let files = [("src/util/ajax/api/client.ts", service), ("backend/src/router/api/client.rs", HANDLERS)];
        let found = check(diagnose, &tree_of(&files));
        let places: Vec<_> = found.iter().map(|item| (item.path.to_str(), item.line, item.column)).collect();
        assert_eq!(places, [(Some("src/util/ajax/api/client.ts"), 2, 3)]);
    }

    #[test]
    fn the_handler_file_has_the_path_of_the_service_file_or_of_its_folder() {
        let service = "export function clientNoneAjax() {}\n";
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
                "The function `clientNoneAjax` has no handler `none` in `backend/src/router/api/client.rs`.".to_owned()
            )]
        );
    }
}
