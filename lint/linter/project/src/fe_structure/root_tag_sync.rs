use std::path::Path;
use std::ptr;

use oxc_ast::AstKind;
use oxc_ast::ast::ArrayExpressionElement;
use oxc_ast::ast::Expression;
use oxc_ast::ast::Function;
use oxc_ast::ast::JSXAttributeValue;
use oxc_ast::ast::JSXElementName;
use oxc_ast::ast::JSXExpression;
use oxc_ast::ast::JSXOpeningElement;
use oxc_ast::ast::Statement;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::File;
use ian_lint_core::file::css::head::Head;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::file::ts::ext::JsxOpeningElementExt as _;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "root-tag-sync",
    reason: Some("A reader finds the styles of a component by the name of its root tag."),
};

type Tag = JSXOpeningElement<'static>;

pub fn diagnose(_root: &Path, files: &FileTree) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for (css_path, file) in files.files() {
        let File::Css { css, .. } = file else { continue };
        if !css_path.starts_with("src") || css_path.starts_with("src/style") {
            continue;
        }
        if !css_path.ends_with("index.css") {
            let problem = "The CSS file does not have the name `index.css`.";
            let fix = "Give the file the name `index.css` and put it in the folder of its component, or move it to `style`.";
            diagnostics.push(Diagnostic::ian_lint(css_path, 1, 1, RULE, problem, fix));
            continue;
        }
        let tsx_path = css_path.with_file_name("index.tsx");
        let Some(File::Ts { ts: tsx }) = files.get(&tsx_path) else {
            let problem = "This `index.css` has no `index.tsx` in its folder.";
            let fix = "Move the component to `index.tsx` in this folder, or move the styles to the component that uses them.";
            diagnostics.push(Diagnostic::ian_lint(css_path, 1, 1, RULE, problem, fix));
            continue;
        };
        if !tsx.imports().any(|(_, from)| from == "./index.css") {
            let problem = "`index.tsx` in the same folder does not import this CSS file.";
            let fix = "Add `import \"./index.css\";` to the `index.tsx` in the same folder, or remove the CSS file.";
            diagnostics.push(Diagnostic::ian_lint(css_path, 1, 1, RULE, problem, fix));
        }
        if !css_path.starts_with("src/component") && !css_path.starts_with("src/page") {
            continue;
        }
        let Some(root_selector) = css.root() else { continue };
        let css_name = &root_selector.head;
        if !matches!(css_name, Head::Id(_) | Head::Class(_)) {
            let problem = format!("The root selector is {css_name}, not an id or a class name.");
            let fix = "Use the id or the class name of the root tag of `index.tsx`.";
            diagnostics.push(Diagnostic::ian_lint(css_path, root_selector.line, root_selector.column, RULE, problem, fix));
            continue;
        }
        let Some(exported_component) = tsx.exported_components().next() else { continue };
        let Some(root_tag) = find_root_tag(tsx, exported_component) else {
            let problem = "The component in `index.tsx` returns no tag with an `id` or a `class`.";
            let fix = format!("Give the outermost tag the name of {css_name}. If that tag is in a different file, move these styles to that component.");
            diagnostics.push(Diagnostic::ian_lint(css_path, root_selector.line, root_selector.column, RULE, problem, fix));
            continue;
        };
        let (tag_line, tag_column) = tsx.position(root_tag.span.start);

        let tag_id = root_tag.attribute("id").and_then(|id| static_string(tsx, id.value.as_ref()?));
        // The first class name of `class="name more"`, of ``class={`name ${more}`}``, of `class={NAME}` or of
        // `class={["name", more]}`.
        let first_class = root_tag.attribute("class").and_then(|class_attribute| {
            let value = class_attribute.value.as_ref()?;
            if let JSXAttributeValue::ExpressionContainer(container) = value
                && let JSXExpression::ArrayExpression(array) = &container.expression
            {
                let ArrayExpressionElement::StringLiteral(first) = array.elements.first()? else { return None };
                return tsx.string(first).split_whitespace().next();
            }
            if let JSXAttributeValue::ExpressionContainer(container) = value
                && let JSXExpression::TemplateLiteral(template) = &container.expression
            {
                let first_part = template.quasis.first()?;
                let text = tsx.text(first_part).trim_start();
                let class_name = text.split_whitespace().next()?;
                // `main-${kind}`: the text has only the start of the name.
                let is_full_name = first_part.tail || class_name.len() < text.len();
                return is_full_name.then_some(class_name);
            }
            static_string(tsx, value)?.split_whitespace().next()
        });
        let tag_name = match (tag_id, first_class) {
            (Some(id), _) => Some(Head::Id(id.to_owned())),
            (None, Some(class_name)) => Some(Head::Class(class_name.to_owned())),
            (None, None) => None,
        };
        match tag_name {
            None => {
                let problem = format!("The `class` of the root tag, at line {tag_line} of `index.tsx`, does not start with a class name.");
                let fix = format!("Make it a string or a template literal that starts with the name of {css_name}.");
                diagnostics.push(Diagnostic::ian_lint(css_path, root_selector.line, root_selector.column, RULE, problem, fix));
            }
            Some(tag_name) if tag_name != *css_name => {
                let problem = format!("The root selector is {css_name}, but the root tag, at line {tag_line} of `index.tsx`, is {tag_name}.");
                let fix = "Use the same id or the same class name in the two files.";
                diagnostics.push(Diagnostic::ian_lint(css_path, root_selector.line, root_selector.column, RULE, problem, fix));
            }
            Some(_) => {}
        }
        if tag_id.is_some() && root_tag.attribute("class").is_some() {
            let problem = "The root tag has an `id` and a `class`.";
            let fix = "Remove the `class`. For a state, use `classList`.";
            diagnostics.push(Diagnostic::ian_lint(&tsx_path, tag_line, tag_column, RULE, problem, fix));
        }
    }
    diagnostics
}

/// The first tag with a name in the last `return` of the component.
///
/// When a tag of a component of the same file comes first, the root tag is the root tag of that component.
fn find_root_tag<'a>(tsx: &'a TsFile, exported_component: &'a Function<'static>) -> Option<&'a Tag> {
    let mut component = exported_component;
    // A component that renders itself has no end.
    let mut visited_components = Vec::new();
    loop {
        if visited_components.iter().any(|visited| ptr::eq(*visited, component)) {
            return None;
        }
        visited_components.push(component);

        let return_span = component.body.as_ref()?.statements.iter().rev().find_map(|statement| {
            let Statement::ReturnStatement(return_statement) = statement else { return None };
            Some(return_statement.span)
        })?;
        let (tag, local_component) = tsx.semantic.nodes().iter().find_map(|node| {
            let AstKind::JSXOpeningElement(tag) = node.kind() else { return None };
            if !return_span.contains_inclusive(tag.span) {
                return None;
            }
            // `id={props.id}` is data of the component, not a name: only a string is a name.
            let has_id = tag.attribute("id").is_some_and(|id| id.value.as_ref().is_some_and(|value| static_string(tsx, value).is_some()));
            if has_id || tag.attribute("class").is_some() {
                return Some((tag, None));
            }
            // An exported component that needs a context renders only `<MainProvider><Content /></MainProvider>`:
            // the tag with the name is in `Content`, a function of the same file that reads the context.
            let JSXElementName::IdentifierReference(component_name) = &tag.name else { return None };
            let local_component = tsx
                .functions()
                .map(|(_, function)| function)
                .find(|function| function.id.as_ref().is_some_and(|id| id.name == component_name.name))?;
            Some((tag, Some(local_component)))
        })?;
        match local_component {
            Some(local_component) => component = local_component,
            None => return Some(tag),
        }
    }
}

/// The text of `"name"`, or of `{NAME}` when `NAME` is a top-level `const` of the file with a string value.
fn static_string(tsx: &TsFile, value: &JSXAttributeValue<'static>) -> Option<&'static str> {
    if let JSXAttributeValue::StringLiteral(literal) = value {
        return Some(tsx.string(literal));
    }
    let JSXAttributeValue::ExpressionContainer(container) = value else { return None };
    let JSXExpression::Identifier(const_name) = &container.expression else { return None };
    let constant = tsx.consts().find(|constant| constant.id.name == const_name.name)?;
    let Expression::StringLiteral(literal) = constant.value else { return None };
    Some(tsx.string(literal))
}
