use std::path::Path;

use oxc_ast::AstKind;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::path::Place;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "ajax-no-extends",
    reason: Some("An ajax file shows the whole request and response in one place, and `extends` hides part of it."),
};

const FIX: &str = "Write the members out in full.";

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") || !matches!(&*Place::new(path).parts(), ["util", "ajax", _, ..]) {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for node in file.semantic.nodes().iter() {
        if let AstKind::Class(class) = node.kind()
            && class.heritage.is_some()
        {
            let (line, column) = file.position(class.span.start);
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, "A class uses `extends`.", FIX));
        } else if let AstKind::TSInterfaceDeclaration(interface) = node.kind()
            && let Some(first) = interface.extends.first()
        {
            let (line, column) = file.position(first.span.start);
            let problem = format!("The interface `{}` uses `extends`.", interface.id.name);
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, FIX));
        }
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use ian_lint_core::diagnostic::Diagnostic;

    use super::diagnose;
    use crate::ts::tests::with_source;

    const PATH: &str = "src/util/ajax/api/account/logout.ts";

    fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
        with_source(Path::new(path), source, diagnose)
    }

    #[test]
    fn an_ajax_file_without_extends_passes() {
        let source = "export interface AccountLogoutRequest {\n    code: string;\n}\n";
        assert!(diagnostics(PATH, source).is_empty());
    }

    #[test]
    fn an_interface_that_extends_fails() {
        let source = "export interface AccountLogoutRequest extends Base {}\n";
        assert_eq!(diagnostics(PATH, source).len(), 1);
    }

    #[test]
    fn a_class_that_extends_fails() {
        let source = "class Foo extends Bar {}\n";
        assert_eq!(diagnostics(PATH, source).len(), 1);
    }

    #[test]
    fn a_file_outside_the_ajax_folder_passes() {
        let source = "export interface Foo extends Base {}\n";
        assert!(diagnostics("src/util/format.ts", source).is_empty());
    }

    #[test]
    fn the_error_is_at_the_class_and_at_the_first_type_after_extends() {
        let source = "export interface AccountLogoutRequest extends Base {}\nexport class Foo extends Bar {}\n";
        let found = diagnostics("src/util/ajax/shared-type.ts", source);
        let errors: Vec<_> = found.iter().map(|item| (item.line, item.column, item.problem.as_str())).collect();
        assert_eq!(errors, [(1, 47, "The interface `AccountLogoutRequest` uses `extends`."), (2, 8, "A class uses `extends`.")]);
        assert!(diagnostics("util/ajax/shared-type.ts", source).is_empty());
    }
}
