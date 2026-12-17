// The action name of `Logger.capture` is not `{name}`.
// Write the action name as the page name, `/`, and the name of the method.
// Why a lint rule: The action name in a log event gives the page and the method that made the event.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::place::in_tests;
use crate::file::ts::TsFile;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::NodeIndex;
use crate::rule::Rule;
use std::iter;

pub const RULE: Rule = Rule {
    id: "capture-action-name",
    reason: Some("The action name in a log event gives the page and the method that made the event."),
};

const BASE: &str = "PageContext";
const SUFFIX: &str = "Page";

pub fn diagnose(path: &Path, file: &TsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    if in_tests(path, srcs) {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for (call, node) in file.nodes.iter().enumerate() {
        let Kind::Call { callee, arguments } = &node.kind else {
            continue;
        };
        if !is_capture(file, *callee) {
            continue;
        }
        let Some(expected) = action_name(file, call) else {
            continue;
        };
        let first = arguments.first();
        let found = first.and_then(|first| if let Kind::String { value } = file.kind(*first) { Some(value.as_str()) } else { None });
        if found != Some(expected.as_str()) {
            let at = first.and_then(|first| file.nodes.get(*first)).unwrap_or(node);
            diagnostics.push(Diagnostic::ian_lint(
                path,
                at.line,
                at.column,
                RULE,
                format!("The action name of `Logger.capture` is not `{expected}`."),
                "Write the action name as the page name, `/`, and the name of the method.",
            ));
        }
    }
    diagnostics
}

/// The page name, `/`, and the name of the method that contains the call. The class of the method extends `PageContext`.
fn action_name(file: &TsFile, call: usize) -> Option<String> {
    let mut method = None;
    for ancestor in ancestors(file, call) {
        if let Kind::ClassMethod { name, .. } = file.kind(ancestor) {
            method = method.or(Some(name.as_str()));
        } else if let Kind::Class { name, extends, .. } = file.kind(ancestor) {
            if extends.as_deref() != Some(BASE) {
                return None;
            }
            let method = method.filter(|method| !method.is_empty())?;
            let name = name.as_deref()?;
            let name = name.strip_suffix(SUFFIX).unwrap_or(name);
            let mut chars = name.chars();
            let first = chars.next()?;
            let page: String = first.to_lowercase().chain(chars).collect();
            return Some(format!("{page}/{method}"));
        }
    }
    None
}

fn is_capture(file: &TsFile, callee: usize) -> bool {
    let Kind::Member { object, property } = file.kind(without_parentheses(file, callee)) else {
        return false;
    };
    if property != "capture" {
        return false;
    }
    identifier_name(file, *object) == Some("Logger")
}

/// The nodes around the node at `index`: its parent first, the program last.
fn ancestors(file: &TsFile, index: NodeIndex) -> impl Iterator<Item = NodeIndex> {
    let parent = |child: NodeIndex| file.nodes.get(child)?.parent;
    iter::successors(parent(index), move |ancestor| parent(*ancestor))
}

/// The expression at `index`, without the parentheses around it.
fn without_parentheses(file: &TsFile, mut index: NodeIndex) -> NodeIndex {
    while let Kind::Parenthesized { inner } = *file.kind(index) {
        index = inner;
    }
    index
}

/// The name, when the expression at `index` is a name.
fn identifier_name(file: &TsFile, index: NodeIndex) -> Option<&str> {
    let Kind::Identifier { name, .. } = file.kind(index) else {
        return None;
    };
    Some(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::Diagnostic;
    use crate::rule::shared::ts::tests::with_source;
    use std::path::Path;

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
