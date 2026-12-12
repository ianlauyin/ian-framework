use std::ffi::OsString;
use std::path::PathBuf;

use crate::config::Side;

pub const USAGE: &str = "Usage: ian-lint [fe|be] [root]";

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Help,
    Check { root: PathBuf, side: Side },
}

pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Command, String> {
    let mut root = None;
    let mut side = None;
    for arg in args {
        if arg == "-h" || arg == "--help" {
            return Ok(Command::Help);
        }
        if let Some(found) = side_arg(&arg) {
            if side.replace(found).is_some() {
                return Err("The side is set two times.".to_owned());
            }
            continue;
        }
        if arg.to_string_lossy().starts_with('-') {
            return Err(format!("`{}` is not an argument.\n{USAGE}", arg.to_string_lossy()));
        }
        if root.replace(PathBuf::from(arg)).is_some() {
            return Err("The root is set two times.".to_owned());
        }
    }
    Ok(Command::Check {
        root: root.unwrap_or_else(|| PathBuf::from(".")),
        side: side.unwrap_or(Side::All),
    })
}

fn side_arg(arg: &OsString) -> Option<Side> {
    if arg == "fe" {
        Some(Side::Fe)
    } else if arg == "be" {
        Some(Side::Be)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Side;
    use std::ffi::OsString;
    use std::path::PathBuf;

    fn run(args: &[&str]) -> Result<Command, String> {
        parse(args.iter().map(OsString::from))
    }

    fn check(root: &str, side: Side) -> Command {
        Command::Check { root: PathBuf::from(root), side }
    }

    #[test]
    fn no_argument_checks_both_sides_of_the_current_folder() {
        assert_eq!(run(&[]), Ok(check(".", Side::All)));
    }

    #[test]
    fn a_side_and_a_root_in_either_order_pass() {
        assert_eq!(run(&["fe"]), Ok(check(".", Side::Fe)));
        assert_eq!(run(&["app"]), Ok(check("app", Side::All)));
        assert_eq!(run(&["be", "app"]), Ok(check("app", Side::Be)));
        assert_eq!(run(&["app", "be"]), Ok(check("app", Side::Be)));
    }

    #[test]
    fn a_help_argument_gives_the_usage() {
        assert_eq!(run(&["--help"]), Ok(Command::Help));
        assert_eq!(run(&["app", "-h"]), Ok(Command::Help));
    }

    #[test]
    fn two_sides_or_two_roots_fail() {
        assert_eq!(run(&["fe", "be"]), Err("The side is set two times.".to_owned()));
        assert_eq!(run(&["app", "other"]), Err("The root is set two times.".to_owned()));
    }

    #[test]
    fn an_argument_that_starts_with_a_dash_fails() {
        assert_eq!(run(&["--fix"]), Err(format!("`--fix` is not an argument.\n{USAGE}")));
    }
}
