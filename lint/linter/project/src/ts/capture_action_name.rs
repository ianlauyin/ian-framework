use std::path::Path;

use oxc_ast::AstKind;
use oxc_ast::ast::Argument;
use oxc_ast::ast::Class;
use oxc_ast::ast::Expression;
use oxc_semantic::NodeId;
use oxc_span::GetSpan;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "capture-action-name",
    reason: Some("The action name in a log event gives the page and the method that made the event."),
};

const BASE: &str = "PageContext";
const SUFFIX: &str = "Page";

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if path.starts_with("test") {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for node in file.semantic.nodes().iter() {
        let AstKind::CallExpression(call) = node.kind() else { continue };
        if !is_capture(&call.callee) {
            continue;
        }
        let Some(expected) = action_name(file, node.id()) else { continue };
        let first = call.arguments.first();
        let found = first.and_then(|first| if let Argument::StringLiteral(literal) = first { Some(file.string(literal)) } else { None });
        if found != Some(expected.as_str()) {
            let (line, column) = file.position(first.map_or(call.span, GetSpan::span).start);
            let problem = format!("The action name of `Logger.capture` is not `{expected}`.");
            let fix = "Write the action name as the page name, `/`, and the name of the method.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    }
    diagnostics
}

/// `Logger.capture`.
fn is_capture(callee: &Expression<'static>) -> bool {
    let Expression::StaticMemberExpression(member) = callee.without_parentheses() else { return false };
    member.property.name == "capture" && matches!(&member.object, Expression::Identifier(object) if object.name == "Logger")
}

/// The page name, `/`, and the name of the method that contains the call. The class of the method extends `PageContext`.
fn action_name(file: &TsFile, call: NodeId) -> Option<String> {
    let mut method = None;
    for ancestor in file.semantic.nodes().ancestor_kinds(call) {
        if let AstKind::MethodDefinition(definition) = ancestor {
            method.get_or_insert_with(|| file.property_name(&definition.key).unwrap_or_default());
        } else if let AstKind::Class(class) = ancestor {
            if base_name(class) != Some(BASE) {
                return None;
            }
            let method = method.filter(|method| !method.is_empty())?;
            let name = class.id.as_ref()?.name.as_str();
            let name = name.strip_suffix(SUFFIX).unwrap_or(name);
            let mut chars = name.chars();
            let first = chars.next()?;
            let page: String = first.to_lowercase().chain(chars).collect();
            return Some(format!("{page}/{method}"));
        }
    }
    None
}

/// The base class, when it is a plain name.
fn base_name(class: &Class<'static>) -> Option<&'static str> {
    let Expression::Identifier(base) = class.heritage.as_ref()?.expression.without_parentheses() else {
        return None;
    };
    Some(base.name.as_str())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use ian_lint_core::diagnostic::Diagnostic;

    use super::diagnose;

    use crate::ts::tests::with_source;

    fn diagnostics(source: &str) -> Vec<Diagnostic> {
        with_source(Path::new("src/page/login/context.ts"), source, diagnose)
    }

    #[test]
    fn an_action_name_with_the_page_and_the_method_passes() {
        let source = "\
export class UserSettingPage extends PageContext<Store> {
    async submit() {
        try {
            await Logger.capture(\"userSetting/submit\", async () => {
                await accountModule.login();
            });
        } finally {
            this.done();
        }
    }
}
class Other {
    run() {
        return Logger.capture(\"app/start\", () => {});
    }
}
Logger.capture(\"app/start\", () => {});
";
        assert!(diagnostics(source).is_empty());
    }

    #[test]
    fn a_different_action_name_fails() {
        let source = "\
export class LoginPage extends PageContext<Store> {
    submit() {
        return Logger.capture(\"login/send\", () => {});
    }
    reset() {
        return Logger.capture(`login/${name}`, () => {});
    }
}
";
        let found = diagnostics(source);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].line, 3);
        assert_eq!(found[0].column, 31);
        assert_eq!(found[0].rule.id, "capture-action-name");
        assert_eq!(found[0].problem, "The action name of `Logger.capture` is not `login/submit`.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Write the action name as the page name, `/`, and the name of the method.");
        assert_eq!(found[1].line, 6);
        assert_eq!(found[1].problem, "The action name of `Logger.capture` is not `login/reset`.");
    }
}
