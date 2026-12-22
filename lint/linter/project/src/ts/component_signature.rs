use std::path::Path;

use oxc_ast::ast::BindingPattern;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "component-signature",
    reason: Some("One form for the signature of each component: the return type `JSX.Element` and the parameter `props`."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") || !file.is_tsx {
        return Vec::new();
    }
    let mut diagnostics = diagnose_return_type(path, file);
    diagnostics.extend(diagnose_parameter_name(path, file));
    diagnostics
}

/// In a `.tsx` file, each function declares its return type, so that `JSX.Element` tells a component.
fn diagnose_return_type(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for (_, function) in file.functions() {
        let Some(id) = &function.id else { continue };
        let name = id.name.as_str();
        let (line, column) = file.position(id.span.start);
        let Some(return_type) = file.return_type(function) else {
            let problem = format!("`{name}` has no return type.");
            let fix = "Add it. A component returns `JSX.Element`.".to_owned();
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
            continue;
        };
        // `JSXElement` of Solid is an alias of `JSX.Element`. The rules that find a component read only `JSX.Element`.
        if return_type == "JSXElement" {
            let problem = format!("`{name}` returns `JSXElement`.");
            let fix = "Write `JSX.Element`.".to_owned();
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    }
    diagnostics
}

fn diagnose_parameter_name(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for (_, function) in file.functions() {
        let Some(return_type) = file.return_type(function) else { continue };
        let Some(parameter) = function.params.items.first() else { continue };
        let is_component = return_type == "JSX.Element";
        let is_props = matches!(&parameter.pattern, BindingPattern::BindingIdentifier(id) if id.name == "props");
        if is_component && !is_props {
            let (line, column) = file.position(parameter.span.start);
            let problem = "The parameter of the component does not have the name `props`.";
            let fix = "Rename it to `props`, and read each prop as `props.name`.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    }
    diagnostics
}
