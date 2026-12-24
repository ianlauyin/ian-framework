use std::ffi::OsStr;
use std::path::Path;

use oxc_ast::AstKind;
use oxc_ast::ast::Expression;
use oxc_ast::ast::StringLiteral;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::File;
use ian_lint_core::file::path::PathExt as _;
use ian_lint_core::file::ts::TsFile;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::lint_ignore::filter_diagnostics;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "page-import",
    reason: Some("A page stays apart from its sibling pages, so a change in one page does not break a different page."),
};

const FOLDER: &str = "page";

pub fn diagnose(_root: &Path, files: &FileTree) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for (path, file) in files.files() {
        let File::Ts { ts } = file else { continue };
        if !is_checked(path) {
            continue;
        }
        let parts: Vec<_> = path.iter().filter_map(OsStr::to_str).collect();
        let ["src", folders @ .., _] = &*parts else { continue };
        let [FOLDER, rest @ ..] = folders else { continue };
        let page = pages(rest);
        if page.is_empty() {
            continue;
        }
        let Some(page_folder) = path.parent().and_then(|dir| dir.ancestors().nth(rest.len())) else {
            continue;
        };
        let mut found = Vec::new();
        for literal in module_paths(ts) {
            let text = ts.string(literal);
            let target = if is_relative(text) {
                let Some(target) = resolve(folders, text) else { continue };
                target
            } else {
                text.split('/').collect()
            };
            let [FOLDER, target @ ..] = &*target else { continue };
            let Some(at) = page.iter().zip(pages(target)).position(|(own, other)| own != other) else {
                continue;
            };
            // The last part can be a file of a parent page, not a sibling page.
            if at + 1 == target.len() && !files.files_below(&page_folder.join(target.join("/"))).into_iter().any(is_checked) {
                continue;
            }
            let (line, column) = ts.position(literal.span.start);
            found.push(Diagnostic::ian_lint(
                path,
                line,
                column,
                RULE,
                format!("`{text}` imports a sibling page."),
                "Move the shared code to a parent page folder, to `component/`, or to `util/`.",
            ));
        }
        diagnostics.extend(filter_diagnostics(found, ts.semantic.source_text()));
    }
    diagnostics
}

/// A TypeScript file that is not a `.d.ts` file, or a CSS file. A folder with only other files, such as images, is not
/// a page folder.
fn is_checked(path: &Path) -> bool {
    let name = path.name().unwrap_or_default();
    name.ends_with(".css") || ((name.ends_with(".ts") || name.ends_with(".tsx")) && !name.ends_with(".d.ts"))
}

/// The page folders at the start of `parts`: the name of a page folder starts with a lower case letter.
fn pages<'a>(parts: &'a [&'a str]) -> &'a [&'a str] {
    let count = parts.iter().take_while(|name| name.starts_with(|first: char| first.is_ascii_lowercase())).count();
    parts.get(..count).unwrap_or_default()
}

fn is_relative(specifier: &str) -> bool {
    specifier == "." || specifier == ".." || specifier.starts_with("./") || specifier.starts_with("../")
}

/// `None` for a path that goes out of the src folder.
fn resolve<'a>(folders: &[&'a str], specifier: &'a str) -> Option<Vec<&'a str>> {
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

/// The path of each import, each export with `from`, and each `import("./x")`.
fn module_paths(file: &TsFile) -> impl Iterator<Item = &'static StringLiteral<'static>> {
    file.semantic.nodes().iter().filter_map(|node| {
        let kind = node.kind();
        if let AstKind::ImportDeclaration(import) = kind {
            Some(&import.source)
        } else if let AstKind::ExportFromDeclaration(export) = kind {
            Some(&export.source)
        } else if let AstKind::ExportAllDeclaration(export) = kind {
            Some(&export.source)
        } else if let AstKind::ImportExpression(import) = kind
            && let Expression::StringLiteral(literal) = &import.source
        {
            Some(&**literal)
        } else {
            None
        }
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use ian_lint_core::diagnostic::Diagnostic;
    use ian_lint_core::file::File;

    use super::diagnose;

    use crate::tests::tree_of;

    fn diagnostics(path: &str, source: &str) -> Vec<Diagnostic> {
        diagnostics_with(path, source, &[])
    }

    /// The tree has the file at `path` and an empty file at each path of `others`.
    fn diagnostics_with(path: &str, source: &str, others: &[&str]) -> Vec<Diagnostic> {
        let mut files: Vec<_> = others.iter().map(|other| (*other, "")).collect();
        files.push((path, source));
        diagnose(Path::new(""), &tree_of(&files))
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
    fn a_component_folder_of_a_sibling_page_fails() {
        assert_eq!(diagnostics("src/page/order/detail/Main/index.tsx", "import {Header} from \"../../list/Main/Header\";\n").len(), 1);
    }

    #[test]
    fn a_file_outside_the_page_folder_passes() {
        assert!(diagnostics("src/component/Card/index.tsx", "import {Login} from \"page/login\";\n").is_empty());
    }

    #[test]
    fn a_sibling_page_fails() {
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
        assert_eq!(found[0].problem, "`../signup/index` imports a sibling page.");
        assert_eq!(
            found[0].fix.as_deref().unwrap_or_default(),
            "Move the shared code to a parent page folder, to `component/`, or to `util/`."
        );
    }

    #[test]
    fn a_sibling_page_folder_fails_and_a_parent_file_passes() {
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
    fn a_file_that_no_rule_reads_is_not_checked() {
        let source = "import {Signup} from \"../signup\";\n";
        let others = ["src/page/account/signup/signup.d.ts", "src/page/account/login/login.d.ts", "page/account/login/index.tsx"];
        let mut files: Vec<_> = others.iter().map(|other| (*other, source)).collect();
        files.push(("src/page/account/login/index.tsx", source));
        let mut files = tree_of(&files);
        files.files.insert(Path::new("src/page/account/signup/README.md").to_path_buf(), File::Other.into());
        files.files.insert(Path::new("src/page/account/signup/logo.svg").to_path_buf(), File::Image { bytes: 1 }.into());
        assert!(diagnose(Path::new(""), &files).is_empty());
    }
}
