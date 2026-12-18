// The name of the file is not `PascalCase` or `index`.
// Give the file the name of its component.
// The name of the file is not `kebab-case`.
// Write the name in lowercase with `-` between the words.
// The name of the file is not `snake_case`.
// Give the file the name of the Rust file that it copies.
// Why a lint rule: The case of a file name tells the kind of the file: a component, a file that copies a Rust file, or other code.

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::case::NameCase;
use crate::file::place::{PackageRelativePath, file_name};
use crate::file::ts::ParsedTypeScriptFile;
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "typescript-file-name-case",
    reason: Some("The case of a file name tells the kind of the file: a component, a file that copies a Rust file, or other code."),
};

pub fn diagnose(path: &Path, _file: &ParsedTypeScriptFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let name = file_name(path);
    // `money.test.ts` has the name `money`.
    let stem = name.split('.').next().unwrap_or(name);
    let place = PackageRelativePath::new(path, srcs);
    let parts = place.parts();
    let folders = if let ["tests", rest @ ..] = &*parts { rest } else { &*parts };
    let (is_correct, problem, fix) = if name.ends_with(".tsx") {
        (
            stem == "index" || NameCase::PascalCase.matches(stem),
            "The name of the file is not `PascalCase` or `index`.",
            "Give the file the name of its component.",
        )
    } else if matches!(folders, ["api", "services" | "views", ..]) {
        (is_snake(stem), "The name of the file is not `snake_case`.", "Give the file the name of the Rust file that it copies.")
    } else {
        (
            NameCase::KebabCase.matches(stem),
            "The name of the file is not `kebab-case`.",
            "Write the name in lowercase with `-` between the words.",
        )
    };
    if is_correct {
        Vec::new()
    } else {
        vec![Diagnostic::ian_project_lint(path, 1, 1, RULE, problem, fix)]
    }
}

fn is_snake(name: &str) -> bool {
    name.starts_with(|first: char| first.is_ascii_lowercase()) && name.split('_').all(|word| !word.is_empty() && word.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::ts::tests::with_srcs;

    fn problems(path: &str) -> Vec<String> {
        with_srcs(Path::new(path), "", &[PathBuf::from("web/src")], diagnose).into_iter().map(|item| item.problem).collect()
    }

    #[test]
    fn a_file_with_the_case_of_its_kind_passes() {
        for path in [
            "web/src/index.tsx",
            "web/src/component/Button/index.tsx",
            "web/src/page/login/Main/BackButton.tsx",
            "web/src/util/tool-meta.ts",
            "web/src/page/login/controller.ts",
            "web/src/util/ajax/shared-type.ts",
            "web/src/api/services/client_group.ts",
            "web/src/api/services/team/member_invite.ts",
            "web/src/api/views/client_view.ts",
            "web/tests/util/money.test.ts",
            "web/tests/api/services/client_group.test.ts",
            "web/tests/component/Button.test.tsx",
        ] {
            assert!(problems(path).is_empty(), "{path}");
        }
    }

    #[test]
    fn a_file_with_a_different_case_fails() {
        let cases = [
            ("web/src/component/Button/button.tsx", "The name of the file is not `PascalCase` or `index`."),
            ("web/src/page/login/Main/back-button.tsx", "The name of the file is not `PascalCase` or `index`."),
            ("web/src/util/toolMeta.ts", "The name of the file is not `kebab-case`."),
            ("web/src/util/product/mpf_accounts.ts", "The name of the file is not `kebab-case`."),
            ("web/tests/util/Money.test.ts", "The name of the file is not `kebab-case`."),
            ("web/src/api/services/client-group.ts", "The name of the file is not `snake_case`."),
            ("web/src/api/views/clientView.ts", "The name of the file is not `snake_case`."),
        ];
        for (path, problem) in cases {
            assert_eq!(problems(path), [problem], "{path}");
        }
    }
}
