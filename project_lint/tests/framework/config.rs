use std::fs;
use std::path::PathBuf;

use ian_project_lint::config::{LintConfig, Ruleset, load_config};

use crate::test_fixtures::{CONFIG, project};

fn load_text(name: &str, text: &str) -> Result<LintConfig, String> {
    let root = project(name, &[("project-lint.json", text.as_bytes())]);
    let config = load_config(&root);
    fs::remove_dir_all(root).map_err(|error| error.to_string())?;
    config
}

#[test]
fn a_config_with_two_package_folders_passes() {
    let root = project("config-ok", &[("project-lint.json", CONFIG.as_bytes())]);
    let config = load_config(&root);
    fs::remove_dir_all(&root).expect("test folder is removed");
    assert_eq!(
        config,
        Ok(LintConfig {
            ruleset: Ruleset::Application,
            frontend: vec![PathBuf::from("web")],
            backend: vec![PathBuf::from("api")],
        })
    );
    let framework = CONFIG.replace("application", "framework").replace("\"web\"", "\"./web\"");
    let framework_config = load_text("config-framework", &framework).expect("config is loaded");
    assert_eq!(framework_config.ruleset, Ruleset::Framework);
    let empty = "{\"ruleset\":\"application\",\"frontend\":{\"packagePaths\":[]},\"backend\":{\"packagePaths\":[]}}";
    load_text("config-empty", empty).unwrap();
}

#[test]
fn a_config_with_no_file_fails() {
    let root = project("config-missing", &[]);
    let config = load_config(&root);
    fs::remove_dir_all(root).expect("test folder is removed");
    config.unwrap_err();
}

#[test]
fn a_ruleset_that_is_not_known_fails() {
    assert_eq!(
        load_text("config-ruleset", &CONFIG.replace("application", "other")),
        Err("project-lint.json: `other` is not a ruleset".to_owned())
    );
}

#[test]
fn a_key_that_is_not_known_fails() {
    load_text("config-key", &CONFIG.replace("\"backend\"", "\"rs\"")).unwrap_err();
}

#[test]
fn a_package_path_that_is_not_a_folder_fails() {
    assert_eq!(
        load_text("config-folder", &CONFIG.replace("\"api\"", "\"apx\"")),
        Err("project-lint.json: `apx` is not a folder".to_owned())
    );
}

#[test]
fn a_package_path_outside_the_root_fails() {
    for path in ["../api", "/api", ""] {
        assert_eq!(
            load_text("config-outside", &CONFIG.replace("\"api\"", &format!("\"{path}\""))),
            Err(format!("project-lint.json: `{path}` is not a package path"))
        );
    }
}
