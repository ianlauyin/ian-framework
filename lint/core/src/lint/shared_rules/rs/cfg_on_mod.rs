use std::path::Path;

use syn::Meta;
use syn::spanned::Spanned as _;

use crate::diagnostic::Diagnostic;
use crate::file::rs::RsFile;
use crate::file::rs::node::Node;
use crate::file::rs::node::Owner;
use crate::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "cfg-on-mod",
    reason: Some("The code for one target is in one module."),
};

pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    let main = path == Path::new("src/main.rs");
    let mut blocks = 0_u32;
    let mut diagnostics = Vec::new();
    for node in &file.nodes {
        let Node::Attribute(attr, owner) = node else {
            continue;
        };
        let Meta::List(list) = &attr.meta else {
            continue;
        };
        if *owner == Owner::Mod || !list.path.is_ident("cfg") || !list.tokens.to_string().contains("target_os") {
            continue;
        }
        let (problem, fix) = if main && *owner == Owner::Block {
            blocks += 1;
            if blocks == 1 {
                continue;
            }
            ("`main.rs` has a second `#[cfg(target_os)]` block.", "Use one block.")
        } else {
            ("`#[cfg(target_os)]` is not on a `mod`.", "Put it on the `mod` line.")
        };
        let start = attr.span().start();
        diagnostics.push(Diagnostic::ian_lint(path, start.line as u32, start.column as u32 + 1, RULE, problem, fix));
    }
    diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::lint::shared_rules::rs::tests::with_source;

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
        assert!(with_source(Path::new("src/lib.rs"), source, diagnose).is_empty());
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
        let found = with_source(Path::new("src/app.rs"), source, diagnose);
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
        assert!(with_source(Path::new("tests/app.rs"), source, diagnose).is_empty());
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
        assert!(with_source(Path::new("src/main.rs"), source, diagnose).is_empty());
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
        let found = with_source(Path::new("src/main.rs"), source, diagnose);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 6);
        assert_eq!(found[0].problem, "`main.rs` has a second `#[cfg(target_os)]` block.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Use one block.");
    }
}
