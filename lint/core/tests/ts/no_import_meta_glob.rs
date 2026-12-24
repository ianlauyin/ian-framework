use ian_lint_core::lint::shared_rules::ts::no_import_meta_glob;

use crate::support::COMPONENT;
use crate::support::UTIL;
use crate::support::check;

#[test]
fn import_meta_glob_fails() {
    let source = "const url = import.meta.url;\nconst LOGOS = import.meta.glob<string>(\"./asset/*.png\", {eager: true, import: \"default\"});";
    for path in [COMPONENT, UTIL] {
        let errors = check(path, no_import_meta_glob::diagnose, source);
        assert_eq!(errors.len(), 1, "{path}");
        assert!(errors[0].starts_with("2 `import.meta.glob` loads files by a pattern."));
        assert!(errors[0].contains("| Import each file"));
    }

    let imports = "import cqsscLogo from \"./asset/cqssc.png\";\nconst url = import.meta.url;\nconst a = meta.glob;";
    assert!(check(UTIL, no_import_meta_glob::diagnose, imports).is_empty());
}
