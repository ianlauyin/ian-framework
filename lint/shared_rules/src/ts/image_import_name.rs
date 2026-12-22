use std::path::Path;

use oxc_ast::ast::ImportDeclarationSpecifier;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::case::Case;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "image-import-name",
    reason: Some("The case of a name tells an imported image from a variable."),
};

const IMAGE_EXTENSIONS: [&str; 6] = ["png", "jpg", "jpeg", "svg", "webp", "gif"];

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    if !path.starts_with("src") {
        return diagnostics;
    }
    for (import, from) in file.imports() {
        let is_image = from.rsplit_once('.').is_some_and(|(_, extension)| IMAGE_EXTENSIONS.contains(&extension));
        if !is_image {
            continue;
        }
        for specifier in import.specifiers.iter().flatten() {
            let ImportDeclarationSpecifier::ImportDefaultSpecifier(specifier) = specifier else { continue };
            let name = specifier.local.name.as_str();
            if Case::Pascal.matches(name) {
                continue;
            }
            let (line, column) = file.position(specifier.span.start);
            let problem = format!("The image import `{name}` is not `PascalCase`.");
            let fix = format!("Rename it to `{}`, and update its uses.", Case::Pascal.convert(name));
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    }
    diagnostics
}
