use std::path::Path;

use oxc_ast::ast::Expression;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::case::Case;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::file::ts::constant::Const;
use ian_lint_core::file::ts::ext::ExpressionExt as _;
use ian_lint_core::lint::rule::Rule;

use crate::file::ts::TsFileExt as _;
use crate::file::ts::ext::CallExpressionExt as _;

pub const RULE: Rule = Rule {
    id: "top-level-name-case",
    reason: Some("The case of a top-level name tells its kind, so a reader knows the kind from each use of the name."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let mut diagnostics = diagnose_consts(path, file);
    diagnostics.extend(diagnose_functions(path, file));
    diagnostics
}

fn diagnose_consts(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if path.starts_with("src/i18n") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for Const { id, value, .. } in file.consts() {
        let value = value.get_inner_expression();
        // `no-assigned-function` reports a function in a `const`.
        if value.is_function_value() {
            continue;
        }
        let name = id.name.as_str();
        let imported_callee = if let Expression::CallExpression(call) = value
            && let Some(callee) = call.plain_callee()
        {
            let mut imports = file.named_imports("solid-js").chain(file.named_imports("ian-framework-fe"));
            imports.find(|(_, local)| callee == *local).map(|(imported, _)| imported)
        } else {
            None
        };
        let is_provider = matches!(value, Expression::StaticMemberExpression(member) if member.property.name == "Provider");
        let (case, kind) = match imported_callee {
            // `page-context` checks the name of a page.
            Some("registerPage") => continue,
            Some("lazy") => (Case::Pascal, "component"),
            _ if is_provider => (Case::Pascal, "component"),
            _ if is_hook_name(name) => (Case::Camel, "hook"),
            _ => (Case::AllUpper, "constant"),
        };
        if case.matches(name) {
            continue;
        }
        let (line, column) = file.position(id.span.start);
        let problem = format!("The {kind} `{name}` is not {}.", case.label());
        let fix = format!("Rename it to `{}`, and update its uses.", case.convert(name));
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}

fn diagnose_functions(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for (_, function) in file.functions() {
        let Some(id) = &function.id else { continue };
        let name = id.name.as_str();
        // `component-signature` makes each component declare the return type `JSX.Element`.
        let (case, kind) = if file.is_component(function) { (Case::Pascal, "component") } else { (Case::Camel, "function") };
        if case.matches(name) {
            continue;
        }
        let (line, column) = file.position(id.span.start);
        let problem = format!("The {kind} `{name}` is not {}.", case.label());
        let fix = format!("Rename it to `{}`, and update its uses.", case.convert(name));
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}

/// `useMain`, but not `user` or `use`.
fn is_hook_name(name: &str) -> bool {
    name.strip_prefix("use").is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_uppercase()))
}

#[cfg(test)]
mod tests {
    use super::is_hook_name;

    #[test]
    fn hook_name_has_an_upper_case_letter_after_use() {
        assert_eq!(["useMain", "useA", "use", "user", "UseMain", "main"].map(is_hook_name), [true, true, false, false, false, false]);
    }
}
