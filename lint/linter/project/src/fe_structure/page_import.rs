use std::ffi::OsStr;
use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::File;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::lint_ignore::filter_diagnostics;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "page-import",
    reason: Some("A change in one page must not break an unrelated page."),
};

pub fn diagnose(files: &FileTree) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for (path, file) in files.files() {
        let File::Ts { ts } = file else { continue };
        let parts: Vec<_> = path.iter().filter_map(OsStr::to_str).collect();
        let ["src", folders @ .., _] = &*parts else { continue };
        let ["page", ..] = folders else { continue };
        let own_page = page(folders);

        let mut found = Vec::new();
        for (_, literal) in ts.import_sources() {
            let specifier = ts.string(literal);
            let Some(target) = target_parts(folders, specifier) else { continue };
            if !is_unrelated_page(files, &own_page, target) {
                continue;
            }
            let (line, column) = ts.position(literal.span.start);
            let problem = format!("`{specifier}` is in an unrelated page.");
            let fix = "Move the shared code to a common parent page, `component/`, or `util/`.";
            found.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
        diagnostics.extend(filter_diagnostics(found, ts.semantic.source_text()));
    }
    diagnostics
}

/// The parts of the imported path from the src folder. `None` for a path that goes out of the src folder.
fn target_parts<'a>(folders: &[&'a str], specifier: &'a str) -> Option<Vec<&'a str>> {
    let is_relative = matches!(specifier.split('/').next(), Some("." | ".."));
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

/// An unrelated page is not the own page, a parent page, or a child page.
///
/// Example: `own_page` is `[page, account, login]`, and `target` is `[page, account, signup, Main, Header]`.
fn is_unrelated_page(files: &FileTree, own_page: &[&str], mut target: Vec<&str>) -> bool {
    if target.first() != Some(&"page") {
        return false;
    }
    // Remove the name of a file, such as `../shared` or `../shared.css`.
    let path = Path::new("src").join(target.join("/"));
    if files.has_file(&path) || !files.has_dir(&path) {
        target.pop();
    }
    let target_page = page(&target);
    !own_page.starts_with(&target_page) && !target_page.starts_with(own_page)
}

/// `["page", "order"]` for `["page", "order", "Main", "Form"]`. `component-folder` gives a component folder, such as
/// `Main`, an uppercase first letter.
fn page<'a>(folders: &[&'a str]) -> Vec<&'a str> {
    folders.iter().copied().take_while(|name| name.starts_with(char::is_lowercase)).collect()
}

#[cfg(test)]
mod tests {
    use ian_lint_core::diagnostic::Diagnostic;

    use super::diagnose;

    use crate::tests::tree_of;

    fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
        diagnostics_with(path, source, &[])
    }

    /// The tree has the file at `path` and an empty file at each path of `others`.
    fn diagnostics_with(path: &str, source: &str, others: &[&str]) -> Vec<Diagnostic> {
        let mut files: Vec<_> = others.iter().map(|other| (*other, "")).collect();
        files.push((path, source));
        diagnose(&tree_of(&files))
    }

    #[test]
    fn a_parent_page_and_the_same_page_pass() {
        let source = "\
import {shared} from \"../shared\";
import {LoginPage} from \"../context\";
import {Form} from \"./Form\";
import {Field} from \"page/account/login/Form/Field\";
import {accountPage} from \"page/account/context\";
import {x} from \"../..\";
export * from \"../../types\";
";
        assert!(diagnostics("src/page/account/login/index.tsx", source).is_empty());
    }

    #[test]
    fn a_child_page_and_a_different_folder_pass() {
        let source = "\
import {Detail} from \"./detail\";
import {format} from \"util/format\";
import {Card} from \"component/Card\";
import {PageContext} from \"ian-framework-fe\";
";
        assert!(diagnostics("src/page/account/index.tsx", source).is_empty());
        assert!(diagnostics("src/page/index.tsx", "import {Account} from \"./account\";\nimport {Login} from \"page/login\";\n").is_empty());
    }

    #[test]
    fn a_component_folder_of_the_root_page_imports_each_page() {
        let source = "\
import {mainPage} from \"../context\";
import {Account} from \"../account/Main\";
const lazy = import(\"../order/detail/Main\");
";
        assert!(diagnostics("src/page/Main/Router.tsx", source).is_empty());
    }

    #[test]
    fn a_component_folder_of_a_parent_page_passes() {
        let source = "\
import {Header} from \"../../Main/Header\";
import {Dialog} from \"page/order/Main/Dialog\";
";
        assert!(diagnostics("src/page/order/detail/Main/index.tsx", source).is_empty());
    }

    #[test]
    fn a_component_folder_of_an_unrelated_page_fails() {
        assert_eq!(diagnostics("src/page/order/detail/Main/index.tsx", "import {Header} from \"../../list/Main/Header\";\n").len(), 1);
    }

    #[test]
    fn a_file_outside_the_page_folder_passes() {
        assert!(diagnostics("src/component/Card/index.tsx", "import {Login} from \"page/login\";\n").is_empty());
    }

    #[test]
    fn an_unrelated_page_fails() {
        let source = "\
import {Signup} from \"../signup/index\";
export {signupPage} from \"page/account/signup/context\";
export * from \"../../order/types\";
import type {Order} from \"page/order/types\";
const lazy = import(\"../signup/Form\");
";
        let found = diagnostics("src/page/account/login/index.tsx", source);
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, [1, 2, 3, 4, 5]);
        let columns: Vec<_> = found.iter().map(|item| item.column).collect();
        assert_eq!(columns, [22, 26, 15, 26, 21]);
        assert_eq!(found[0].rule.id, "page-import");
        assert_eq!(found[0].problem, "`../signup/index` is in an unrelated page.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Move the shared code to a common parent page, `component/`, or `util/`.");
    }

    #[test]
    fn an_unrelated_page_folder_fails_and_a_parent_file_passes() {
        let source = "\
import {Signup} from \"../signup\";
import {shared} from \"../shared\";
import {Order} from \"page/order\";
";
        let others = ["src/page/account/signup/index.tsx", "src/page/account/shared.ts"];
        let found = diagnostics_with("src/page/account/login/index.tsx", source, &others);
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, [1]);
    }

    #[test]
    fn an_ignore_comment_stops_the_rule() {
        let source = "\
// ian-lint-ignore --rule page-import: the reason
import {Signup} from \"../signup/index\";
";
        assert!(diagnostics("src/page/account/login/index.tsx", source).is_empty());
    }

    #[test]
    fn a_relative_path_out_of_the_src_folder_passes() {
        assert!(diagnostics("src/page/login/context.ts", "import {x} from \"../../../../page/order/types\";\n").is_empty());
    }

    #[test]
    fn a_file_with_an_extension_of_a_parent_page_passes() {
        let source = "import \"../shared.css\";\nimport \"../signup/index.css\";\n";
        let others = ["src/page/account/shared.css", "src/page/account/signup/index.css"];
        let found = diagnostics_with("src/page/account/login/index.tsx", source, &others);
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, [2]);
    }
}
