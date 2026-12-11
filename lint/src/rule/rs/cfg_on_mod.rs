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
use crate::file::place::Place;
use crate::file::rs::{RsFile, position};
use crate::rule::Rule;

pub const RULE: Rule = Rule {
    id: "cfg-on-mod",
    reason: Some("The code for one target stays in its module, and `main.rs` starts it in one place."),
};

pub fn diagnose(path: &Path, file: &RsFile, srcs: &[PathBuf]) -> Vec<Diagnostic> {
    let mut pass = Pass {
        path,
        diagnostics: Vec::new(),
        main: Place::new(path, srcs).is_file("main.rs"),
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
            self.diagnostics.push(Diagnostic::ian_lint(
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
                self.diagnostics.push(Diagnostic::ian_lint(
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
