use std::path::Path;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::path::PathExt as _;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "router-folder",
    reason: Some("Each feature of the API is one folder or one file, so a new access tier or a new permission does not move a file."),
};

const TIERS: [&str; 2] = ["public", "protected"];

pub fn diagnose(_root: &Path, files: &FileTree) -> Vec<Diagnostic> {
    let api = Path::new("src/router/api");
    let mut diagnostics = Vec::new();
    for folder in files.dirs() {
        let name = folder.name().unwrap_or_default();
        if !TIERS.contains(&name) || folder == api || !folder.starts_with(api) {
            continue;
        }
        // The tree has all the files of the package, and only a Rust file makes a folder a part of the router.
        if !files.files_below(folder).iter().any(|path| path.extension().is_some_and(|extension| extension == "rs")) {
            continue;
        }
        diagnostics.push(Diagnostic::ian_lint(
            folder,
            1,
            1,
            RULE,
            format!("The folder `{name}` is an access tier."),
            "Give the folder the name of its feature, and put the access tier in the module file of the feature.",
        ));
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::fe::tests::tree;

    #[test]
    fn a_router_with_feature_folders_passes() {
        let files = tree(&[
            "src/router.rs",
            "src/router/routes.rs",
            "src/router/api.rs",
            "src/router/api/account.rs",
            "src/router/api/account/login.rs",
            "src/router/api/team/member/invite.rs",
        ]);
        assert!(diagnose(Path::new(""), &files).is_empty());
    }

    #[test]
    fn a_folder_outside_the_api_router_passes() {
        let files = tree(&["src/public/page.rs", "src/ops/router/api/public/password.rs", "src/ops/router/api/password.rs"]);
        assert!(diagnose(Path::new(""), &files).is_empty());
    }

    #[test]
    fn a_feature_file_directly_in_the_api_router_passes() {
        let files = tree(&["src/router/api.rs", "src/router/api/account.rs", "src/router/api/client.rs", "src/router/api/account/logout.rs"]);
        assert!(diagnose(Path::new(""), &files).is_empty());
    }

    #[test]
    fn an_access_tier_folder_fails() {
        let files = tree(&["src/router/api/public/account/login.rs", "src/router/api/account/protected/logout.rs"]);
        let found = diagnose(Path::new(""), &files);
        let problems: Vec<_> = found.iter().map(|item| (item.path.to_str(), item.problem.as_str())).collect();
        assert_eq!(
            problems,
            [
                (Some("src/router/api/account/protected"), "The folder `protected` is an access tier."),
                (Some("src/router/api/public"), "The folder `public` is an access tier."),
            ]
        );
        assert_eq!(found[0].rule.id, "router-folder");
        assert_eq!(
            found[0].fix.as_deref().unwrap_or_default(),
            "Give the folder the name of its feature, and put the access tier in the module file of the feature."
        );
    }

    #[test]
    fn an_access_tier_folder_with_no_rust_file_passes() {
        let files = tree(&["src/router/api/public/account/login.ts", "src/router/api/account.rs"]);
        assert!(diagnose(Path::new(""), &files).is_empty());
    }
}
