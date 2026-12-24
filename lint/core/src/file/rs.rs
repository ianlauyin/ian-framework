pub mod comment;
pub mod node;
pub mod panic_site;
pub mod test_item;

use proc_macro2::LineColumn;
use syn::Item;
use syn::ItemUse;
use syn::Path;
use syn::UseTree;

use crate::file::rs::comment::Comment;
use crate::file::rs::node::Node;
use crate::file::rs::panic_site::PanicSite;
use crate::file::rs::test_item::TestModule;
use crate::file::rs::test_item::extract_tests;

pub struct RsFile {
    /// The parts of the syntax tree that the rules read, in the order of the source. The test items are not in it.
    pub nodes: Vec<Node>,
    pub comments: Vec<Comment>,
    pub test_modules: Vec<TestModule>,
}

impl RsFile {
    pub fn parse(source: &str) -> Result<Self, String> {
        let mut ast = syn::parse_file(source).map_err(|error| {
            let start = error.span().start();
            format!("{}:{}: The file does not parse: {error}", start.line, start.column + 1)
        })?;
        let test_modules = extract_tests(&mut ast.items);
        // The tree is leaked, so that each node has the `'static` lifetime: the lint keeps each file until it exits,
        // and the process frees the memory at its end.
        let nodes = Node::of_file(Box::leak(Box::new(ast)));
        Ok(Self {
            nodes,
            comments: comment::comments(source),
            test_modules,
        })
    }

    /// The items at the top level of the file.
    pub fn items(&self) -> &'static [Item] {
        if let Some(Node::Items(items)) = self.nodes.first() { items } else { &[] }
    }

    /// The items of the file, then the items of each inline module.
    pub fn modules(&self) -> impl Iterator<Item = &'static [Item]> {
        self.nodes.iter().filter_map(|node| if let Node::Items(items) = node { Some(*items) } else { None })
    }

    /// The place of each `use` and each path that starts with `prefix`. The place is the last segment of `prefix`.
    ///
    /// A `*` before the end of `prefix` gives no place.
    pub fn uses_of(&self, prefix: &[&str]) -> Vec<LineColumn> {
        let mut places = Vec::new();
        for node in &self.nodes {
            if let Node::Path(path) = node {
                places.extend(find_in_path(path, prefix));
            } else if let Node::Use(item) = node {
                places.extend(find_in_use(item, prefix));
            }
        }
        places
    }

    /// The nodes that are not in a `const` item: the compiler runs the code of a `const` item.
    pub fn run_time_nodes(&self) -> impl Iterator<Item = &Node> {
        let mut in_const = 0;
        self.nodes.iter().filter(move |node| {
            if in_const > 0 {
                in_const -= 1;
                return false;
            }
            if let Node::Const(count) = node {
                in_const = *count;
            }
            true
        })
    }

    /// The code that can stop the process at run time.
    pub fn panic_sites(&self) -> impl Iterator<Item = PanicSite> {
        self.run_time_nodes().filter_map(PanicSite::of_node)
    }
}

/// `std::env::var` starts with `std::env`: the place is `env`.
fn find_in_path(path: &Path, prefix: &[&str]) -> Option<LineColumn> {
    if path.segments.len() < prefix.len() || path.segments.iter().zip(prefix).any(|(segment, name)| segment.ident != name) {
        return None;
    }
    let last = path.segments.iter().take(prefix.len()).next_back()?;
    Some(last.ident.span().start())
}

/// `use std::{env, env::var}` has two places for `std::env`.
fn find_in_use(item: &ItemUse, prefix: &[&str]) -> Vec<LineColumn> {
    let mut places = Vec::new();
    // Each entry is a part of the `use` tree, and the names that the part must start with.
    let mut parts = vec![(&item.tree, prefix)];
    while let Some((tree, names)) = parts.pop() {
        let Some((first, rest)) = names.split_first() else { continue };
        let ident = match tree {
            UseTree::Path(path) => &path.ident,
            UseTree::Name(name) => &name.ident,
            UseTree::Rename(name) => &name.ident,
            UseTree::Group(group) => {
                parts.extend(group.items.iter().rev().map(|part| (part, names)));
                continue;
            }
            UseTree::Glob(_) => continue,
        };
        if ident != first {
            continue;
        }
        if rest.is_empty() {
            places.push(ident.span().start());
        } else if let UseTree::Path(path) = tree {
            parts.push((&path.tree, rest));
        }
    }
    places
}

#[cfg(test)]
mod tests {
    use super::RsFile;

    fn lines(source: &str) -> Vec<usize> {
        RsFile::parse(source).unwrap().uses_of(&["std", "env"]).iter().map(|at| at.line).collect()
    }

    #[test]
    fn uses_of_finds_each_use_and_each_path() {
        let source = "\
use std::env;
use std::env::var as read;
use std::env::*;
use std::{env, fs};
use std::{env::{self, VarError}, fs};
use ::std::env::temp_dir;

fn load() {
    let _ = std::env::var(name());
    let _: std::env::VarError = error();
    assert!(::std::env::var(name()).is_ok());
}
";
        assert_eq!(lines(source), [1, 2, 3, 4, 5, 6, 9, 10, 11]);
    }

    #[test]
    fn uses_of_does_not_find_a_different_path() {
        let source = "\
use std::fs;
use std::*;
use crate::env::home;

fn sample(env: u8) -> u8 {
    let _ = \"std::env::var\";
    let _ = env::required(name());
    let _ = other::std::env::var();
    env
}
";
        assert!(lines(source).is_empty());
    }
}
