use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

use crate::file::path::FePathExt as _;
use crate::file::path::PathExt as _;
use crate::file::ts::TsFileExt as _;

pub const RULE: Rule = Rule {
    id: "import-boundary",
    reason: Some("Shared code must not depend on the code that uses it. Each module has one instance, and `module/index.ts` registers it."),
};

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    if path.starts_with("test") {
        return Vec::new();
    }
    let folder = path.folder_in_src().unwrap_or_default();
    let denied: &[&str] = match folder {
        "component" => &["page", "module"],
        "util" | "i18n" => &["page", "module", "component"],
        "module" => &["page", "component"],
        _ => &[],
    };
    let own_module = path.ancestors().skip(1).find(|ancestor| ancestor.parent() == Some(Path::new("src/module")));

    let mut diagnostics = Vec::new();
    for (is_type, source) in file.import_sources() {
        if is_type {
            continue;
        }
        let import_path = file.string(source);
        let Some(target) = path.import_target(import_path) else { continue };
        let Some(to) = target.folder_in_src() else { continue };
        if denied.contains(&to) {
            let (line, column) = file.position(source.span.start);
            let problem = format!("`{folder}/` must not import a value from `{import_path}`.");
            let fix = "Move the shared code to `util/`, or pass the data through `Props`. For a type, use `import type`.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        } else if to == "module" {
            // `src/index.tsx` imports `./module` to run `module/index.ts`, which registers the modules.
            let is_registration = path == Path::new("src/index.tsx") && target == Path::new("src/module");
            let is_in_own_module = own_module.is_some_and(|module| target.starts_with(module));
            if is_registration || is_in_own_module || path == Path::new("src/module/index.ts") {
                continue;
            }
            let (line, column) = file.position(source.span.start);
            let problem = format!("Only `module/index.ts` can import a value from `{import_path}`.");
            let fix = "Call an action through `this.appModules`. Read the store with `moduleState`. For a type, use `import type`.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    }
    diagnostics
}
