use std::path::Path;

use oxc_ast::AstKind;
use oxc_ast::ast::ArrayExpressionElement;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::Decorator;
use oxc_ast::ast::Expression;
use oxc_ast::ast::RegExpFlags;
use regex::Regex;
use regex::RegexBuilder;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::File;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

use crate::file::ts::TsFileExt as _;

pub const RULE: Rule = Rule {
    id: "log-usage",
    reason: Some("The app starts the logger in one place, each page action goes to the log through `@Log`, and the log masks a value only by its key in an object."),
};

pub fn diagnose(files: &FileTree) -> Vec<Diagnostic> {
    if let Some(diagnostic) = misplaced_init(files) {
        return vec![diagnostic];
    }
    let patterns = mask_patterns(files);
    let mut diagnostics = Vec::new();
    for path in files.files_below(Path::new("src/page")).into_iter().filter(|path| path.ends_with("context.ts")) {
        let Some(file) = files.get(path).and_then(File::ts) else { continue };
        for node in file.semantic.nodes().iter() {
            if let AstKind::CallExpression(call) = node.kind()
                && call.callee.is_specific_member_access("Logger", "capture")
            {
                let (line, column) = file.position(call.span.start);
                let problem = "The page context calls `Logger.capture`.";
                let fix = "Remove the call, and put the `@Log` decorator on the action.";
                diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
            }
            let AstKind::MethodDefinition(method) = node.kind() else { continue };
            if !method.decorators.iter().any(is_log) {
                continue;
            }
            let method_name = file.property_name(&method.key).unwrap_or_default();
            for param in &method.value.params.items {
                let BindingPattern::BindingIdentifier(id) = &param.pattern else { continue };
                let name = id.name.as_str();
                if !patterns.iter().any(|pattern| pattern.is_match(name)) {
                    continue;
                }
                let (line, column) = file.position(param.span.start);
                let problem = format!("The log does not mask the parameter `{name}` of the @Log method `{method_name}`.");
                let fix = format!("Move `{name}` into an object parameter.");
                diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
            }
        }
    }
    diagnostics
}

/// The first `Logger.init` call in a file of `src` that is not `src/index.tsx`. One is sufficient, because a second call
/// throws. A project with no call is correct: its backend can have no log route.
fn misplaced_init(files: &FileTree) -> Option<Diagnostic> {
    files.files_below(Path::new("src")).into_iter().filter(|path| *path != Path::new("src/index.tsx")).find_map(|path| {
        let file = files.get(path)?.ts()?;
        let call = file.semantic.nodes().iter().find_map(|node| {
            let AstKind::CallExpression(call) = node.kind() else { return None };
            call.callee.is_specific_member_access("Logger", "init").then_some(call)
        })?;
        let (line, column) = file.position(call.span.start);
        let problem = "`Logger.init` is not in `src/index.tsx`.";
        let fix = "Move the `Logger.init` call to `src/index.tsx`.";
        Some(Diagnostic::ian_lint(path, line, column, RULE, problem, fix))
    })
}

/// The RegExp literals of `maskPatterns` in `src/index.tsx`. The value is an array, or the name of a top-level `const`
/// with an array. A pattern that the `regex` crate cannot read is not used.
fn mask_patterns(files: &FileTree) -> Vec<Regex> {
    let Some(index) = files.get(Path::new("src/index.tsx")).and_then(File::ts) else {
        return Vec::new();
    };
    let mut patterns = Vec::new();
    for node in index.semantic.nodes().iter() {
        let AstKind::ObjectProperty(property) = node.kind() else { continue };
        if index.property_name(&property.key) != Some("maskPatterns") {
            continue;
        }
        let value = if let Expression::Identifier(name) = &property.value {
            index.find_const(name.name.as_str()).map(|constant| constant.value)
        } else {
            Some(&property.value)
        };
        let Some(Expression::ArrayExpression(array)) = value else { continue };
        for element in &array.elements {
            let ArrayExpressionElement::RegExpLiteral(literal) = element else { continue };
            let ignores_case = literal.regex.flags.contains(RegExpFlags::I);
            if let Ok(pattern) = RegexBuilder::new(literal.regex.pattern.text.as_str()).case_insensitive(ignores_case).build() {
                patterns.push(pattern);
            }
        }
    }
    patterns
}

fn is_log(decorator: &Decorator) -> bool {
    let name = if let Expression::CallExpression(call) = &decorator.expression {
        &call.callee
    } else {
        &decorator.expression
    };
    matches!(name, Expression::Identifier(name) if name.name == "Log")
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use oxc_ast::AstKind;

    use ian_lint_core::file::File;
    use ian_lint_core::file::ts::TsFile;
    use ian_lint_core::file_tree::FileTree;

    use super::is_log;
    use super::mask_patterns;

    fn patterns(index: &str) -> Vec<String> {
        let path = Path::new("src/index.tsx");
        let ts = Box::new(TsFile::parse(path, index).unwrap());
        let files = FileTree {
            files: [(path.to_path_buf(), File::Ts { ts }.into())].into(),
        };
        mask_patterns(&files).iter().map(|pattern| pattern.as_str().to_owned()).collect()
    }

    #[test]
    fn mask_patterns_are_in_the_array_or_in_the_constant() {
        assert_eq!(patterns("Logger.init({maskPatterns: [/token/i, \"text\", /^key$/]});"), ["token", "^key$"]);
        assert_eq!(patterns("const PATTERNS = [/token/];\nLogger.init({maskPatterns: PATTERNS});"), ["token"]);
        assert!(patterns("Logger.init({other: [/token/]});").is_empty());
        assert!(mask_patterns(&FileTree::default()).is_empty());
    }

    #[test]
    fn is_log_is_the_decorator_with_or_without_a_call() {
        let file = TsFile::parse(Path::new("a.ts"), "class A { @Log a() {} @Log(\"b\") b() {} @Loading c() {} @x.Log d() {} }").unwrap();
        let decorators = file
            .semantic
            .nodes()
            .iter()
            .filter_map(|node| if let AstKind::Decorator(decorator) = node.kind() { Some(decorator) } else { None });
        assert_eq!(decorators.map(is_log).collect::<Vec<_>>(), [true, true, false, false]);
    }
}
