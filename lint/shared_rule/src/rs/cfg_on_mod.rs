use std::path::Path;

use syn::Meta;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file::rs::node::Node;
use ian_lint_core::file::rs::node::Owner;
use ian_lint_core::file::rs::position::SpannedExt as _;
use ian_lint_core::lint::rule::Rule;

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
        let (line, column) = attr.position();
        diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
    }
    diagnostics
}
