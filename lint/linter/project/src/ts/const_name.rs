use std::path::Path;

use oxc_ast::ast::Expression;
use oxc_ast::ast::ImportDeclarationSpecifier;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::case::Case;
use ian_lint_core::file::ts::Const;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::file::ts::ext::StrExt as _;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "const-name",
    reason: Some("The case of a top-level `const` tells if it is a value, a component, a context or a page."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    if !path.starts_with("src") {
        return diagnostics;
    }
    for Const { id, value, .. } in file.consts() {
        let value = value.get_inner_expression();
        if matches!(value, Expression::FunctionExpression(_) | Expression::ArrowFunctionExpression(_)) {
            continue;
        }
        let name = id.name.as_str();
        let callee_name = if let Expression::CallExpression(call) = value
            && let Expression::Identifier(callee) = &call.callee
        {
            Some(imported_name(file, callee.name.as_str()))
        } else {
            None
        };
        let is_provider = matches!(value, Expression::StaticMemberExpression(member) if member.property.name == "Provider");
        let (case, role) = match callee_name {
            Some("createContext") => (Case::Pascal, "a context"),
            Some("lazy" | "async") => (Case::Pascal, "a component"),
            Some("registerPage") => (Case::Camel, "a page"),
            _ if is_provider => (Case::Pascal, "a component"),
            _ if name.is_hook_name() => (Case::Camel, "a hook"),
            _ => (Case::AllUpper, "a top-level `const` value"),
        };
        if case.matches(name) {
            continue;
        }
        let (line, column) = file.position(id.span.start);
        let problem = format!("`{name}` is {role}, but is not {}.", case.label());
        let fix = format!("Rename it to `{}`, and update its uses.", case.convert(name));
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}

/// The name that the file imports as `local`: `registerPage` for `import {registerPage as register}`. A name that
/// the file does not import stays as it is.
fn imported_name<'a>(file: &'a TsFile, local: &'a str) -> &'a str {
    file.imports()
        .flat_map(|(import, _)| import.specifiers.iter().flatten())
        .find_map(|specifier| {
            let ImportDeclarationSpecifier::ImportSpecifier(specifier) = specifier else { return None };
            (specifier.local.name == local).then(|| specifier.imported.name().as_str())
        })
        .unwrap_or(local)
}
