use std::path::Path;

use oxc_ast::ast::ClassElement;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::file::ts::ext::ClassElementExt as _;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "single-method-class",
    reason: Some("A function name is clearer than `Class.method()`."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for (class, class_name) in file.exported_static_classes() {
        let mut public = class.body.body.iter().filter(|member| !member.is_private()).filter_map(|member| {
            let name = file.property_name(member.property_key()?).unwrap_or_default();
            Some((name, matches!(member, ClassElement::MethodDefinition(_))))
        });
        let (Some((method, true)), None) = (public.next(), public.next()) else { continue };
        let subject = class_name.strip_suffix("Util").unwrap_or(class_name);
        let (line, column) = file.position(class.span.start);
        let problem = format!("The class `{class_name}` has only one public method, `{method}`.");
        let fix = format!("Change it to `export function {method}{subject}()`, and delete the class.");
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}
