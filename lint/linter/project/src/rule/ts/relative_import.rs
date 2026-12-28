use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::lint::rule::Rule;

use crate::file::path::FePathExt as _;
use crate::file::ts::TsFileExt as _;

pub const RULE: Rule = Rule {
    id: "relative-import",
    reason: Some("An alias path is the same in each file, so a search finds each use, and a file can move without a change to its imports."),
};

/// Each file below these folders has an alias. The folder itself has no alias.
const ALIAS_FOLDERS: [&str; 4] = ["src/component", "src/util", "src/module", "src/page"];

pub fn diagnose(path: &Path, file: &TsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for (_, source) in file.import_sources() {
        let import_path = file.string(source);
        if !import_path.starts_with('.') {
            continue;
        }
        let (line, column) = file.position(source.span.start);
        if let Some(alias) = alias_of_target(path, import_path) {
            let problem = format!("`{import_path}` is a relative path to a file that has an alias.");
            let fix = format!("Import `{alias}`.");
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
            continue;
        }
        let parent_count = import_path.split('/').filter(|part| *part == "..").count();
        if parent_count > 2 {
            let problem = format!("`{import_path}` goes up more than 2 folders.");
            let fix = "In a test, import a file of `src` through its alias. In `src`, move the imported file to `component/`, `util/`, `module/`, or `page/`, and import its alias.";
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    }
    diagnostics
}

/// `util/money` for `../../util/money`. `None` for a target with no alias, and for a target in the folder of the file.
fn alias_of_target(path: &Path, import_path: &str) -> Option<String> {
    let folder = path.parent()?;
    let target = path.import_target(import_path)?;
    let is_in_own_folder = folder != Path::new("src") && target.starts_with(folder);
    if is_in_own_folder {
        return None;
    }
    // Only `i18n` itself has an alias, so `../i18n/en` has none.
    let is_i18n = target == Path::new("src/i18n");
    let is_in_alias_folder = ALIAS_FOLDERS.iter().any(|alias| target != Path::new(alias) && target.starts_with(alias));
    if !is_i18n && !is_in_alias_folder {
        return None;
    }
    let alias = target.strip_prefix("src").ok()?;
    Some(alias.display().to_string())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::alias_of_target;

    #[test]
    fn alias_of_target_is_only_of_a_file_in_a_different_folder_with_an_alias() {
        let alias = |path: &str, import_path: &str| alias_of_target(Path::new(path), import_path);
        assert_eq!(alias("src/page/login/context.ts", "../../util/money").as_deref(), Some("util/money"));
        assert_eq!(alias("src/index.tsx", "./util/money").as_deref(), Some("util/money"));
        assert_eq!(alias("src/util/money.ts", "../i18n").as_deref(), Some("i18n"));
        assert_eq!(alias("src/util/money.ts", "../i18n/en"), None);
        assert_eq!(alias("src/util/money.ts", "./format"), None);
        assert_eq!(alias("src/page/login/context.ts", "../../util"), None);
        assert_eq!(alias("src/page/login/context.ts", "../../style/a"), None);
        assert_eq!(alias("test/a.ts", "../src/util/money"), None);
    }
}
