//! The rules for the two sides of a project: each one checks the frontend package against the backend crate.

pub mod ajax_handler;
pub(crate) mod ajax_pair;
pub mod ajax_path;
pub mod ajax_tree;
pub mod ajax_type;
pub mod ajax_view_tree;
pub mod error_message_sync;

use std::path::Path;
use std::path::PathBuf;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "other-side",
    reason: Some("The two sides of a project are checked against each other, so the linter must read the two sides."),
};

/// The folder of the frontend package and the folder of the backend crate. The two folders have the same parent.
const FRONTEND: &str = "frontend";
const BACKEND: &str = "backend";

/// The arguments are the files of the two sides and the two `src` folders: the frontend one, then the backend one.
type Check = fn(&FileTree, &[PathBuf]) -> Vec<Diagnostic>;

const RULES: [Check; 6] = [
    ajax_handler::diagnose,
    ajax_path::diagnose,
    ajax_tree::diagnose,
    ajax_type::diagnose,
    ajax_view_tree::diagnose,
    error_message_sync::diagnose,
];

/// Runs all the cross rules when the other side is next to the root. It is one structure rule, so the other side is
/// read one time only.
pub fn diagnose(root: &Path, files: &FileTree) -> Vec<Diagnostic> {
    let is_frontend = root.join("package.json").is_file();
    let other = Path::new("..").join(if is_frontend { BACKEND } else { FRONTEND });
    let other_side = root.join(&other);
    if !other_side.is_dir() {
        return Vec::new();
    }
    let other_files = match FileTree::walk(&other_side) {
        Ok(other_files) => other_files,
        Err(error) => {
            let fix = "Correct the file, then run the command again.";
            return vec![Diagnostic::ian_lint(&other, 1, 1, RULE, format!("The linter cannot read the other side. {error}"), fix)];
        }
    };
    let mut both = files.clone();
    both.files.extend(other_files.files.into_iter().map(|(path, file)| (other.join(path), file)));
    let src = PathBuf::from("src");
    let other_src = other.join("src");
    let srcs = if is_frontend { [src, other_src] } else { [other_src, src] };
    RULES.iter().flat_map(|rule| rule(&both, &srcs)).collect()
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::fs;
    use std::path::Path;
    use std::process;

    use ian_lint_core::file_tree::FileTree;

    use super::diagnose;

    /// The path and the rule id of each diagnostic of `side` in a project with these files.
    fn found(name: &str, side: &str, files: &[(&str, &str)]) -> Vec<(String, &'static str)> {
        let project = env::temp_dir().join(format!("ian-lint-cross-{name}-{side}-{}", process::id()));
        for (path, text) in files {
            let path = project.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let root = project.join(side);
        let diagnostics = diagnose(&root, &FileTree::walk(&root).unwrap());
        fs::remove_dir_all(project).unwrap();
        diagnostics.into_iter().map(|diagnostic| (diagnostic.path.display().to_string(), diagnostic.rule.id)).collect()
    }

    const SERVICE: (&str, &str) = ("frontend/src/util/ajax/api/team.ts", "");
    const PACKAGE: (&str, &str) = ("frontend/package.json", "{}");

    #[test]
    fn each_side_reads_the_other_side() {
        let files = [PACKAGE, SERVICE, ("backend/src/router/api/account.rs", "")];
        assert_eq!(found("two", "frontend", &files), [("src/util/ajax/api/team.ts".to_owned(), "ajax-tree")]);
        assert_eq!(found("two", "backend", &files), [("../frontend/src/util/ajax/api/team.ts".to_owned(), "ajax-tree")]);
    }

    #[test]
    fn a_root_with_no_other_side_passes() {
        assert!(found("one", "frontend", &[PACKAGE, SERVICE]).is_empty());
    }

    #[test]
    fn an_other_side_that_the_parser_cannot_read_fails() {
        let files = [PACKAGE, SERVICE, ("backend/src/lib.rs", "fn (")];
        assert_eq!(found("error", "frontend", &files), [(Path::new("../backend").display().to_string(), "other-side")]);
    }
}
