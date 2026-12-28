use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "test-mod-name-and-place",
    reason: Some("Each source file has its unit tests at the same place and with the same name."),
};

pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for module in &file.test_modules {
        if module.name != "test" {
            diagnostics.push(Diagnostic::ian_lint(
                path,
                module.line,
                module.column,
                RULE,
                format!("The test module has the name `{}`.", module.name),
                "Name the test module `test`.",
            ));
        }
        if !module.is_last {
            diagnostics.push(Diagnostic::ian_lint(
                path,
                module.line,
                module.column,
                RULE,
                "The test module is not the last item of the file.",
                "Move the test module to the end of the file.",
            ));
        }
    }
    diagnostics
}
