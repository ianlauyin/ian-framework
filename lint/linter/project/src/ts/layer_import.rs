use std::ffi::OsStr;
use std::path::Path;

use oxc_ast::AstKind;
use oxc_ast::ast::Expression;
use oxc_ast::ast::ImportDeclarationSpecifier;
use oxc_ast::ast::StringLiteral;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "layer-import",
    reason: Some("The top folders are layers. A lower layer that imports a higher layer makes a cycle and cannot be used alone."),
};

/// A file in the first folder does not import a file in the other folders.
const LAYERS: [(&str, &[&str]); 4] = [
    ("component", &["page", "module"]),
    ("util", &["component", "page", "module"]),
    ("i18n", &["component", "page", "module"]),
    ("module", &["component", "page"]),
];
const PACKAGE: &str = "ian-framework-fe";
const MODULE_STATE: &str = "moduleState";

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let parts: Vec<_> = path.iter().filter_map(OsStr::to_str).collect();
    let ["src", folders @ .., _] = &*parts else { return Vec::new() };
    let Some(from) = folders.first() else { return Vec::new() };
    let Some((_, denied)) = LAYERS.iter().find(|(layer, _)| layer == from) else { return Vec::new() };
    let mut diagnostics = Vec::new();
    for node in file.semantic.nodes().iter() {
        let Some(literal) = source(node.kind()) else { continue };
        let text = file.string(literal);
        let is_module_state = |name: &ImportDeclarationSpecifier| matches!(name, ImportDeclarationSpecifier::ImportSpecifier(name) if name.imported.name() == MODULE_STATE);
        if *from == "component"
            && text == PACKAGE
            && let AstKind::ImportDeclaration(import) = node.kind()
            && import.specifiers.iter().flatten().any(is_module_state)
        {
            let (line, column) = file.position(literal.span.start);
            let problem = format!("A component imports `{MODULE_STATE}`.");
            let fix = "Read the module state in the page, and pass the value to the component as a prop.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
        if let Some(to) = target(folders, text).and_then(|target| target.first().copied())
            && denied.contains(&to)
        {
            let (line, column) = file.position(literal.span.start);
            let problem = format!("A file in `{from}` imports `{text}` from `{to}`.");
            let fix = "Move the shared code to a folder that the two folders can import.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    }
    diagnostics
}

/// The path of an import, of an export with `from`, and of an `import("./x")`.
fn source(kind: AstKind<'static>) -> Option<&'static StringLiteral<'static>> {
    if let AstKind::ImportDeclaration(import) = kind {
        Some(&import.source)
    } else if let AstKind::ExportFromDeclaration(export) = kind {
        Some(&export.source)
    } else if let AstKind::ExportAllDeclaration(export) = kind {
        Some(&export.source)
    } else if let AstKind::ImportExpression(import) = kind
        && let Expression::StringLiteral(literal) = &import.source
    {
        Some(literal)
    } else {
        None
    }
}

/// The parts of the path that the specifier gives. A relative path starts at `folders`, the folder of the file.
/// `None` for a relative path that goes out of the src folder.
fn target<'a>(folders: &[&'a str], specifier: &'a str) -> Option<Vec<&'a str>> {
    let is_relative = specifier == "." || specifier == ".." || specifier.starts_with("./") || specifier.starts_with("../");
    if !is_relative {
        return Some(specifier.split('/').collect());
    }
    let mut target = folders.to_vec();
    for part in specifier.split('/') {
        match part {
            "." | "" => {}
            ".." => {
                target.pop()?;
            }
            _ => target.push(part),
        }
    }
    Some(target)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::diagnose;

    use crate::ts::tests::with_source;

    fn problems(path: &str, source: &str) -> Vec<(u32, String)> {
        let found = with_source(Path::new(path), source, diagnose);
        found.into_iter().map(|item| (item.line, item.problem)).collect()
    }

    #[test]
    fn an_import_of_a_lower_layer_passes() {
        let component = "import {i18n} from \"i18n\";\nimport {Icon} from \"../Icon\";\nimport {formatMoney} from \"util/money\";\nimport {Show} from \"solid-js\";\n";
        assert!(problems("src/component/Button/index.tsx", component).is_empty());
        let page = "import {Button} from \"component/Button\";\nimport {moduleState} from \"ian-framework-fe\";\nimport {mainPage} from \"../context\";\n";
        assert!(problems("src/page/login/Main/index.tsx", page).is_empty());
        let test = "import {Button} from \"component/Button\";\nimport {loginPage} from \"page/login/context\";\n";
        assert!(problems("tests/util/money.test.ts", test).is_empty());
    }

    #[test]
    fn an_import_of_a_higher_layer_fails() {
        let source = "import type {Store} from \"page/login/type\";\nimport {moduleState} from \"ian-framework-fe\";\nexport * from \"../../module/clients\";\n";
        assert_eq!(
            problems("src/component/Button/index.tsx", source),
            [
                (1, "A file in `component` imports `page/login/type` from `page`.".to_owned()),
                (2, "A component imports `moduleState`.".to_owned()),
                (3, "A file in `component` imports `../../module/clients` from `module`.".to_owned()),
            ]
        );
        let lower = "import {Button} from \"component/Button\";\nconst page = import(\"page/login/context\");\nimport {x} from \"module/clients\";\n";
        for path in ["src/util/money.ts", "src/i18n/en/index.ts"] {
            let lines = problems(path, lower);
            assert_eq!(lines.iter().map(|(line, _)| *line).collect::<Vec<_>>(), [1, 2, 3], "{path}");
        }
        let found = problems("src/module/clients/index.ts", lower);
        assert_eq!(found.iter().map(|(line, _)| *line).collect::<Vec<_>>(), [1, 2]);
    }

    #[test]
    fn the_error_is_at_the_path_and_a_file_outside_src_is_not_checked() {
        let source = "import type {Store} from \"page/login/type\";\nimport {moduleState} from \"ian-framework-fe\";\nexport * from \"../../module/clients\";\n";
        let found = with_source(Path::new("src/component/Button/index.tsx"), source, diagnose);
        assert_eq!(found.iter().map(|item| item.column).collect::<Vec<_>>(), [26, 27, 15]);
        assert!(problems("util/money.ts", "import {Button} from \"component/Button\";\n").is_empty());
    }
}
