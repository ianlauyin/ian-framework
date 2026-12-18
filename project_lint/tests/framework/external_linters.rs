use std::path::{Path, PathBuf};
use std::{env, fs, process};

use ian_project_lint::diagnostic::Linter;
use ian_project_lint::external_linter::stylelint;

fn package(name: &str, files: &[&str]) -> PathBuf {
    let root = env::temp_dir().join(format!("ian-project-lint-stylelint-{name}-{}", process::id()));
    for path in files {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }
    root
}

#[test]
fn stylelint_does_not_run_with_no_css_below_src() {
    let root = package("no-css", &["web/stylelint.config.js", "web/src/index.tsx"]);
    let packages = [PathBuf::from("web")];
    assert!(stylelint::run(&root, &packages, &[]).unwrap().is_empty());
    assert!(stylelint::run(&root, &packages, &[Path::new("web/coverage/base.css"), Path::new("api/src/a.css")]).unwrap().is_empty());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn package_with_no_stylelint_configuration_is_a_failure() {
    let root = package("no-config", &["web/src/index.tsx"]);
    let failure = stylelint::run(&root, &[PathBuf::from("web")], &[]).unwrap_err();
    fs::remove_dir_all(root).unwrap();
    assert_eq!(failure.linter, Linter::Stylelint);
    assert!(failure.output.ends_with("has no Stylelint configuration. Add a `stylelint.config.js` to the frontend project."));
}
