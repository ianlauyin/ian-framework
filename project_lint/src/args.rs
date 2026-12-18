use std::ffi::OsString;
use std::path::PathBuf;

use crate::config::CheckScope;

pub const USAGE: &str = "Usage: ian-project-lint [frontend|backend] [--] [root]";

#[derive(Debug, PartialEq, Eq)]
pub enum LintCommand {
    Help,
    Check { root: PathBuf, side: CheckScope },
}

pub fn parse_args(args: impl IntoIterator<Item = OsString>) -> Result<LintCommand, String> {
    let mut root = None;
    let mut side = None;
    let mut root_only = false;
    for arg in args {
        if !root_only {
            if arg == "--" {
                root_only = true;
                continue;
            }
            if arg == "-h" || arg == "--help" {
                return Ok(LintCommand::Help);
            }
            if let Some(found) = parse_scope_arg(&arg) {
                if side.replace(found).is_some() {
                    return Err("The side is set two times.".to_owned());
                }
                continue;
            }
            if arg.to_string_lossy().starts_with('-') {
                return Err(format!("`{}` is not an argument.\n{USAGE}", arg.to_string_lossy()));
            }
        }
        if root.replace(PathBuf::from(arg)).is_some() {
            return Err("The root is set two times.".to_owned());
        }
    }
    Ok(LintCommand::Check {
        root: root.unwrap_or_else(|| PathBuf::from(".")),
        side: side.unwrap_or(CheckScope::All),
    })
}

fn parse_scope_arg(arg: &OsString) -> Option<CheckScope> {
    if arg == "frontend" {
        Some(CheckScope::Frontend)
    } else if arg == "backend" {
        Some(CheckScope::Backend)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CheckScope;
    use std::ffi::OsString;
    use std::path::PathBuf;

    fn run(args: &[&str]) -> Result<LintCommand, String> {
        parse_args(args.iter().map(OsString::from))
    }

    fn check(root: &str, side: CheckScope) -> LintCommand {
        LintCommand::Check { root: PathBuf::from(root), side }
    }

    #[test]
    fn no_argument_checks_both_sides_of_the_current_folder() {
        assert_eq!(run(&[]), Ok(check(".", CheckScope::All)));
    }

    #[test]
    fn a_side_and_a_root_in_either_order_pass() {
        assert_eq!(run(&["frontend"]), Ok(check(".", CheckScope::Frontend)));
        assert_eq!(run(&["app"]), Ok(check("app", CheckScope::All)));
        assert_eq!(run(&["backend", "app"]), Ok(check("app", CheckScope::Backend)));
        assert_eq!(run(&["app", "backend"]), Ok(check("app", CheckScope::Backend)));
    }

    #[test]
    fn a_help_argument_gives_the_usage() {
        assert_eq!(run(&["--help"]), Ok(LintCommand::Help));
        assert_eq!(run(&["app", "-h"]), Ok(LintCommand::Help));
    }

    #[test]
    fn a_scope_name_after_the_separator_is_a_root() {
        assert_eq!(run(&["--", "frontend"]), Ok(check("frontend", CheckScope::All)));
        assert_eq!(run(&["frontend", "--", "backend"]), Ok(check("backend", CheckScope::Frontend)));
        assert_eq!(run(&["--", "--help"]), Ok(check("--help", CheckScope::All)));
        assert_eq!(run(&["--", "frontend", "backend"]), Err("The root is set two times.".to_owned()));
    }

    #[test]
    fn two_sides_or_two_roots_fail() {
        assert_eq!(run(&["frontend", "backend"]), Err("The side is set two times.".to_owned()));
        assert_eq!(run(&["app", "other"]), Err("The root is set two times.".to_owned()));
    }

    #[test]
    fn an_argument_that_starts_with_a_dash_fails() {
        assert_eq!(run(&["--fix"]), Err(format!("`--fix` is not an argument.\n{USAGE}")));
    }
}
