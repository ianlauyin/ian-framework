use std::ffi::OsStr;
use std::path::Path;

use oxc_ast::AstKind;
use oxc_ast::ast::Expression;
use oxc_ast::ast::StringLiteral;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "module-import",
    reason: Some("Only a page reaches a module, so a component cannot call a module directly."),
};

const FOLDER: &str = "module";
const ENTRY: &str = "index.tsx";
const MODULE_ENTRY: &str = "module/index.ts";

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if path.starts_with("test") || path == Path::new("src").join(ENTRY) || path == Path::new("src").join(MODULE_ENTRY) {
        return Vec::new();
    }
    // A file outside the src folder is also checked.
    let parts: Vec<_> = path.strip_prefix("src").unwrap_or(path).iter().filter_map(OsStr::to_str).collect();
    let Some((_, folders)) = parts.split_last() else { return Vec::new() };
    let own = if let [FOLDER, name, ..] = folders { Some(*name) } else { None };
    let mut diagnostics = Vec::new();
    for literal in module_paths(file) {
        let text = file.string(literal);
        let target = if is_relative(text) {
            let Some(target) = resolve(folders, text) else { continue };
            target
        } else {
            text.split('/').collect()
        };
        let [FOLDER, rest @ ..] = &*target else { continue };
        if own.is_some() && rest.first().copied() == own {
            continue;
        }
        let (line, column) = file.position(literal.span.start);
        let problem = format!("`{text}` imports a module outside `{ENTRY}` and `{MODULE_ENTRY}`.");
        let fix = format!(
            "Use the module through `this.modules` in a page context or a module, or read its store with `moduleState`. Only `{ENTRY}` in the src folder and `{MODULE_ENTRY}` import a module."
        );
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}

fn is_relative(specifier: &str) -> bool {
    specifier == "." || specifier == ".." || specifier.starts_with("./") || specifier.starts_with("../")
}

/// The folders and the name that the relative path gives. `None` for a path out of the src folder.
fn resolve<'a>(folders: &[&'a str], specifier: &'a str) -> Option<Vec<&'a str>> {
    let mut target = folders.to_vec();
    for part in specifier.split('/') {
        if part == ".." {
            target.pop()?;
        } else if part != "." && !part.is_empty() {
            target.push(part);
        }
    }
    Some(target)
}

/// The path of each import, each export with `from`, and each `import("./x")`. An import or an export of only types
/// is not in the list.
fn module_paths(file: &TsFile) -> impl Iterator<Item = &'static StringLiteral<'static>> {
    file.semantic.nodes().iter().filter_map(|node| {
        let kind = node.kind();
        if let AstKind::ImportDeclaration(import) = kind {
            import.import_kind.is_value().then_some(&import.source)
        } else if let AstKind::ExportFromDeclaration(export) = kind {
            export.export_kind.is_value().then_some(&export.source)
        } else if let AstKind::ExportAllDeclaration(export) = kind {
            export.export_kind.is_value().then_some(&export.source)
        } else if let AstKind::ImportExpression(import) = kind
            && let Expression::StringLiteral(literal) = &import.source
        {
            Some(&**literal)
        } else {
            None
        }
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use ian_lint_core::diagnostic::Diagnostic;

    use super::diagnose;

    use crate::ts::tests::with_source;

    fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
        with_source(Path::new(path), source, diagnose)
    }

    #[test]
    fn the_index_in_the_src_folder_passes() {
        let source = "\
import \"module/account\";
import {cartModule} from \"./module/cart\";
";
        assert!(diagnostics("src/index.tsx", source).is_empty());
    }

    #[test]
    fn the_index_in_the_module_folder_passes() {
        let source = "\
import {AccountModule} from \"./account\";
import {CartModule} from \"module/cart\";
";
        assert!(diagnostics("src/module/index.ts", source).is_empty());
    }

    #[test]
    fn a_file_in_the_same_module_passes() {
        let source = "\
import type {AccountStore} from \"./types\";
import {format} from \"module/account/format\";
";
        assert!(diagnostics("src/module/account/index.ts", source).is_empty());
    }

    #[test]
    fn a_type_import_passes() {
        let source = "\
import type {AccountStore} from \"module/account/types\";
export type {AccountStore} from \"module/account/types\";
export type * from \"module/account/types\";
";
        assert!(diagnostics("src/page/login/context.ts", source).is_empty());
    }

    #[test]
    fn an_import_of_a_different_folder_passes() {
        let source = "\
import {format} from \"util/format\";
import {Card} from \"component/Card\";
import {Module} from \"ian-framework-fe\";
import {modulePath} from \"module-path\";
import {loginPage} from \"../context\";
";
        assert!(diagnostics("src/page/login/Main/index.tsx", source).is_empty());
    }

    #[test]
    fn an_import_of_a_module_in_a_different_file_fails() {
        let source = "\
import {accountModule} from \"module/account\";
export {cartModule} from \"module/cart\";
export * from \"../../../module/cart\";
import \"../../../module\";
const lazy = import(\"module/account\");
";
        let found = diagnostics("src/page/login/Main/index.tsx", source);
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, [1, 2, 3, 4, 5]);
        assert_eq!(found[0].rule.id, "module-import");
        assert_eq!(found[0].problem, "`module/account` imports a module outside `index.tsx` and `module/index.ts`.");
        assert_eq!(
            found[0].fix.as_deref().unwrap_or_default(),
            "Use the module through `this.modules` in a page context or a module, or read its store with `moduleState`. Only `index.tsx` in the src folder and `module/index.ts` import a module."
        );
    }

    #[test]
    fn a_different_module_and_a_nested_index_fail() {
        assert_eq!(diagnostics("src/module/account/index.ts", "import {cartModule} from \"../cart\";\n").len(), 1);
        assert_eq!(diagnostics("src/page/index.tsx", "import {cartModule} from \"module/cart\";\n").len(), 1);
        assert_eq!(diagnostics("src/App.tsx", "import {cartModule} from \"./module/cart\";\n").len(), 1);
    }

    #[test]
    fn a_relative_path_out_of_the_src_folder_passes() {
        assert!(diagnostics("src/page/login/context.ts", "import {x} from \"../../../../module/account\";\n").is_empty());
    }

    #[test]
    fn a_file_outside_the_src_folder_is_checked() {
        assert_eq!(diagnostics("script/account.ts", "import {AccountModule} from \"module/account\";\n").len(), 1);
    }

    #[test]
    fn a_test_file_passes() {
        assert!(diagnostics("test/module/account/index.test.ts", "import {AccountModule} from \"module/account\";\n").is_empty());
    }
}
