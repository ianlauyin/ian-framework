use std::path::Path;

use ian_lint_core::file::rs::RsFile;
use ian_lint_shared_rule::rs::cfg_on_mod::diagnose;

#[test]
fn a_target_cfg_on_a_mod_line_passes() {
    let source = "\
#[cfg(target_os = \"linux\")]
mod monitor;
#[cfg(all(feature = \"monitor\", target_os = \"linux\"))]
mod disk {
    fn read() {}
}
#[cfg(feature = \"auth\")]
fn auth() {}
";
    assert!(diagnose(Path::new("src/lib.rs"), &RsFile::parse(source).unwrap()).is_empty());
}

#[test]
fn a_target_cfg_on_an_item_fails() {
    let source = "\
#[cfg(target_os = \"linux\")]
fn spawn() {}

#[cfg(not(target_os = \"linux\"))]
use crate::monitor;

struct State {
    #[cfg(target_os = \"linux\")]
    load: u8,
}

fn run() {
    #[cfg(target_os = \"linux\")]
    {
        spawn();
    }
}
";
    let found = diagnose(Path::new("src/app.rs"), &RsFile::parse(source).unwrap());
    let lines: Vec<_> = found.iter().map(|item| item.line).collect();
    assert_eq!(lines, [1, 4, 8, 13]);
    assert_eq!(found[0].rule.id, "cfg-on-mod");
    assert_eq!(found[0].problem, "`#[cfg(target_os)]` is not on a `mod`.");
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Put it on the `mod` line.");
}

#[test]
fn a_file_that_is_not_in_src_passes() {
    let source = "\
#[cfg(target_os = \"linux\")]
fn spawn() {}
";
    assert!(diagnose(Path::new("tests/app.rs"), &RsFile::parse(source).unwrap()).is_empty());
}

#[test]
fn one_target_block_in_main_passes() {
    let source = "\
#[cfg(target_os = \"linux\")]
mod monitor;

fn main() {
    #[cfg(target_os = \"linux\")]
    {
        monitor::spawn();
    }
}
";
    assert!(diagnose(Path::new("src/main.rs"), &RsFile::parse(source).unwrap()).is_empty());
}

#[test]
fn a_second_target_block_in_main_fails() {
    let source = "\
fn main() {
    #[cfg(target_os = \"linux\")]
    {
        cpu();
    }
    #[cfg(target_os = \"linux\")]
    {
        disk();
    }
}
";
    let found = diagnose(Path::new("src/main.rs"), &RsFile::parse(source).unwrap());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 6);
    assert_eq!(found[0].problem, "`main.rs` has a second `#[cfg(target_os)]` block.");
    assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Use one block.");
}
