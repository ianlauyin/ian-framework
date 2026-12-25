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

pub const RULE: Rule = Rule {
    id: "log-secret-param",
    reason: Some("The log masks a value only by its key in an object, so a secret parameter of a `@Log` method goes to the log as plain text."),
};

pub fn diagnose(_root: &Path, files: &FileTree) -> Vec<Diagnostic> {
    let patterns = mask_patterns(files);
    if patterns.is_empty() {
        return Vec::new();
    }
    let mut diagnostics = Vec::new();
    for path in files.files_below(Path::new("src/page")).into_iter().filter(|path| path.ends_with("context.ts")) {
        let Some(File::Ts { ts: file }) = files.get(path) else { continue };
        for node in file.semantic.nodes().iter() {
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

/// The RegExp literals of `maskPatterns` in `src/index.tsx`. The value is an array, or the name of a top-level `const`
/// with an array. A pattern that the `regex` crate cannot read is not used.
fn mask_patterns(files: &FileTree) -> Vec<Regex> {
    let Some(File::Ts { ts: index }) = files.get(Path::new("src/index.tsx")) else {
        return Vec::new();
    };
    let mut patterns = Vec::new();
    for node in index.semantic.nodes().iter() {
        let AstKind::ObjectProperty(property) = node.kind() else { continue };
        if index.property_name(&property.key) != Some("maskPatterns") {
            continue;
        }
        let value = if let Expression::Identifier(name) = &property.value {
            index.consts().find(|constant| constant.id.name == name.name).map(|constant| constant.value)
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
