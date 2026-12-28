use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::ExitCode;

use ian_lint::rule::RULES;
use ian_lint_core::LintConfig;
use serde_json::Value;

const CONFIG_FILE: &str = "lint.config.json";

#[allow(clippy::print_stderr, reason = "This program writes the config error to the terminal.")]
fn main() -> ExitCode {
    let (fe, be) = match read_folders() {
        Ok(folders) => folders,
        Err(error) => {
            eprintln!("{CONFIG_FILE}: {error}");
            return ExitCode::from(2);
        }
    };
    let config = LintConfig {
        fe: Some(Path::new(&fe)),
        be: Some(Path::new(&be)),
    };
    ian_lint_core::run(&RULES, &config)
}

/// The folders of the frontend and the backend, from `fe` and `be` of `lint.config.json` in the current folder. A key that is
/// omitted, or a folder with no file, gives `frontend` and `backend`.
fn read_folders() -> Result<(String, String), String> {
    let config = match fs::read_to_string(CONFIG_FILE) {
        Ok(text) => serde_json::from_str(&text).map_err(|error| error.to_string())?,
        Err(error) if error.kind() == ErrorKind::NotFound => Value::Null,
        Err(error) => return Err(error.to_string()),
    };
    let folder = |key: &str, default: &str| match config.get(key) {
        None => Ok(default.to_owned()),
        Some(Value::String(folder)) => Ok(folder.clone()),
        Some(_) => Err(format!("`{key}` is not a string.")),
    };
    Ok((folder("fe", "frontend")?, folder("be", "backend")?))
}
