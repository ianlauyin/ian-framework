use ian_lint::rule::fe_structure::no_lone_index;

use crate::support::check_sources;

/// The errors for a tree of empty files.
fn check_paths(paths: &[&str]) -> Vec<String> {
    let sources: Vec<_> = paths.iter().map(|path| (*path, "")).collect();
    check_sources(no_lone_index::diagnose, &sources)
}

#[test]
fn index_tsx_is_not_alone_in_its_folder() {
    let passes = [
        "src/index.tsx",
        "src/component/SaveButton.tsx",
        "src/component/Button/index.tsx",
        "src/component/Button/index.css",
        "src/component/Dialog/index.tsx",
        "src/component/Dialog/type.ts",
        "src/component/Table/index.tsx",
        "src/component/Table/Row/index.tsx",
        "src/component/Table/Row/index.css",
        "src/page/about/index.tsx",
        "src/page/login/Main/Header.tsx",
        "src/page/login/Main/Form/index.tsx",
        "src/page/login/Main/Form/index.css",
        "other/Card/index.tsx",
    ];
    assert_eq!(check_paths(&passes), Vec::<String>::new());

    for folder in ["src", "src/component", "src/page/login/Main"] {
        let path = format!("{folder}/Card/index.tsx");
        assert_eq!(
            check_paths(&[&path]),
            [format!(
                "{path}:1 `index.tsx` is the only file in the folder `Card`. | Move the file to `Card.tsx` in the parent folder, and update its relative imports."
            )]
        );
    }
}
