// `#[cfg(target_os)]` is not on a `mod` line.
// Put the attribute on the `mod` line of the module.
// `main.rs` has more than one `#[cfg(target_os)]` block.
// Start all the code for that target in one block.
// Why a lint rule: The code for one target stays in its module, and `main.rs` starts it in one place.

use std::path::{Path, PathBuf};

use proc_macro2::{TokenStream, TokenTree};
use syn::spanned::Spanned as _;
use syn::visit::Visit;
use syn::{Attribute, ExprBlock, ItemMod, Meta};

use crate::diagnostic::Diagnostic;
use crate::file::place::PackageRelativePath;
use crate::file::rs::{ParsedRustFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "target-os-module-gates",
    reason: Some("The code for one target stays in its module, and `main.rs` starts it in one place."),
};

pub fn diagnose(path: &Path, file: &ParsedRustFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut pass = Pass {
        path,
        diagnostics: Vec::new(),
        main: PackageRelativePath::new(path, srcs).is_file("main.rs"),
        blocks: 0,
    };
    pass.visit_file(&file.ast);
    pass.diagnostics
}

struct Pass<'a> {
    path: &'a Path,
    diagnostics: Vec<Diagnostic>,
    main: bool,
    blocks: u32,
}

impl Visit<'_> for Pass<'_> {
    fn visit_attribute(&mut self, attr: &Attribute) {
        if is_target_cfg(attr) {
            let (line, column) = position(attr.span());
            self.diagnostics.push(Diagnostic::ian_project_lint(
                self.path,
                line,
                column,
                RULE,
                "`#[cfg(target_os)]` is not on a `mod` line.",
                "Put the attribute on the `mod` line of the module.",
            ));
        }
    }

    fn visit_item_mod(&mut self, module: &ItemMod) {
        if let Some((_, items)) = &module.content {
            for item in items {
                self.visit_item(item);
            }
        }
    }

    fn visit_expr_block(&mut self, block: &ExprBlock) {
        for attr in &block.attrs {
            if !self.main || !is_target_cfg(attr) {
                self.visit_attribute(attr);
                continue;
            }
            self.blocks += 1;
            if self.blocks > 1 {
                let (line, column) = position(attr.span());
                self.diagnostics.push(Diagnostic::ian_project_lint(
                    self.path,
                    line,
                    column,
                    RULE,
                    "`main.rs` has more than one `#[cfg(target_os)]` block.",
                    "Start all the code for that target in one block.",
                ));
            }
        }
        self.visit_block(&block.block);
    }
}

fn is_target_cfg(attr: &Attribute) -> bool {
    if !attr.path().is_ident("cfg") {
        return false;
    }
    if let Meta::List(list) = &attr.meta { names_target(list.tokens.clone()) } else { false }
}

fn names_target(tokens: TokenStream) -> bool {
    tokens.into_iter().any(|tree| match tree {
        TokenTree::Ident(ident) => ident == "target_os",
        TokenTree::Group(group) => names_target(group.stream()),
        TokenTree::Punct(_) | TokenTree::Literal(_) => false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rule::rs::tests::with_source;
    use std::path::{Path, PathBuf};

    fn srcs() -> Vec<PathBuf> {
        vec![PathBuf::from("api/src")]
    }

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
        assert!(with_source(Path::new("api/src/lib.rs"), source, &srcs(), diagnose).is_empty());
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
        let found = with_source(Path::new("api/src/app.rs"), source, &srcs(), diagnose);
        let lines: Vec<_> = found.iter().map(|item| item.line).collect();
        assert_eq!(lines, [1, 4, 8, 13]);
        assert_eq!(found[0].rule.id, "target-os-module-gates");
        assert_eq!(found[0].problem, "`#[cfg(target_os)]` is not on a `mod` line.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Put the attribute on the `mod` line of the module.");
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
        assert!(with_source(Path::new("api/src/main.rs"), source, &srcs(), diagnose).is_empty());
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
        let found = with_source(Path::new("api/src/main.rs"), source, &srcs(), diagnose);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 6);
        assert_eq!(found[0].problem, "`main.rs` has more than one `#[cfg(target_os)]` block.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Start all the code for that target in one block.");
    }
}
