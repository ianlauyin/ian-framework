//! Each `index.css` of a component or a module, and each CSS file of a page, has only one root selector.
//!
//! The root selector is the first selector at the top level of the file.
//! A top-level `@media`, `@supports`, `@container` or `@layer` block can contain the root selector again.
//!
//! The rule compares only the first simple selector and if the selector is only that: it accepts `.a > .c` after the root `.a > .b`.
//!
//! Why a lint rule: it is a structure of the CSS files.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::css::CssFile;
use crate::file::place::PackageRelativePath;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "single-root-selector",
    reason: Some("A second root selector is not inside the component, so its styles can change tags of a different component."),
};

pub fn diagnose(path: &Path, file: &CssFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let place = PackageRelativePath::new(path, srcs);
    let is_checked = place.in_folder("page") || (path.ends_with("index.css") && (place.in_folder("component") || place.in_folder("module")));
    if !is_checked {
        return diagnostics;
    }
    let Some(root) = file.selectors.first() else {
        return diagnostics;
    };
    for selector in file
        .selectors
        .iter()
        .filter(|selector| !selector.nested && (selector.head != root.head || selector.head_only != root.head_only))
    {
        let head = &root.head;
        let (problem, fix) = if selector.head == *head {
            (
                format!("A selector that starts with {head} is at the top level, not in the block of the root selector."),
                format!("Move the part after {head} into the block of {head}."),
            )
        } else {
            (
                format!("{} is a second root selector. The root selector of this file is {head}.", selector.head),
                format!("Nest it in {head}, or move its tag to a new component folder that has its own `index.css`."),
            )
        };
        diagnostics.push(Diagnostic::ian_project_lint(path, selector.line, selector.column, RULE, problem, fix));
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Ruleset;
    use crate::file::ParsedSourceFile;
    use crate::rule::check::check_file;
    use std::env;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process;
    use std::sync::atomic::{AtomicU32, Ordering};

    fn check(source: &str) -> Vec<(u32, String)> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = "src/module/main/Footer/index.css";
        let root = env::temp_dir().join(format!("ian-project-lint-root-{}-{}", process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        let path = Path::new(path);
        let srcs = [PathBuf::from("src")];
        fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
        fs::write(root.join(path), source).unwrap();
        let file = ParsedSourceFile::read_and_parse(&root, path, &srcs, &[]).unwrap().unwrap();
        let checked = check_file(path, &file, &srcs, Ruleset::Application);
        fs::remove_dir_all(&root).unwrap();
        checked
            .into_iter()
            .filter(|diagnostic| diagnostic.rule == RULE)
            .map(|diagnostic| (diagnostic.line, diagnostic.problem))
            .collect()
    }

    #[test]
    fn one_root_selector_passes() {
        let source = "
#main-footer {
    display: flex;

    > .contact {
        color: red;
    }
}
";
        assert!(check(source).is_empty());
    }

    #[test]
    fn root_selector_in_media_block_passes() {
        let source = "
.main-footer {
    display: flex;
}

@media (width <= 480px) {
    .main-footer {
        display: block;
    }
}

@keyframes main-footer-fade {
    from { opacity: 0; }
    to { opacity: 1; }
}
";
        assert!(check(source).is_empty());
    }

    #[test]
    fn second_root_selector_fails() {
        let source = "
#main-footer {
    display: flex;
}

.main-footer-text {
    color: red;
}
";
        let errors = check(source);
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].0, 6);
        assert!(errors[0].1.contains("`.main-footer-text` is a second root selector"));
        assert!(errors[0].1.contains("`#main-footer`"));
    }

    #[test]
    fn selector_list_fails() {
        let errors = check(".main-footer, .main-header { display: flex; }");
        assert_eq!(errors.len(), 1);
        assert!(errors[0].1.contains("`.main-header`"));
    }

    #[test]
    fn different_selector_in_media_block_fails() {
        let source = "
.main-footer {
    display: flex;
}

@media (width <= 480px) {
    .main-header {
        display: block;
    }
}
";
        let errors = check(source);
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].0, 7);
    }
}
