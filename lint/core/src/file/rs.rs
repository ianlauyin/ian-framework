pub mod comment;
pub mod derive;
pub mod exception_call;
pub mod function;
pub mod node;
pub mod panic_site;
pub mod position;
pub mod test_item;

use syn::Item;
use syn::ItemUse;
use syn::Path;
use syn::UseTree;

use crate::file::rs::comment::Comment;
use crate::file::rs::function::Function;
use crate::file::rs::node::Node;
use crate::file::rs::panic_site::PanicSite;
use crate::file::rs::position::SpannedExt as _;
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

    /// The items of the file, then the items of each inline module.
    pub fn modules(&self) -> impl Iterator<Item = &'static [Item]> {
        self.nodes.iter().filter_map(|node| if let Node::Items(items) = node { Some(*items) } else { None })
    }

    /// The functions and the methods of the file and of each inline module.
    pub fn functions(&self) -> impl Iterator<Item = Function> {
        self.modules().flatten().flat_map(Function::of_item)
    }

    /// The place of each `use` and each path that starts with `prefix`. The place is the line and the column of the last
    /// segment of `prefix`.
    ///
    /// A `*` before the end of `prefix` gives no place.
    pub fn uses_of(&self, prefix: &[&str]) -> Vec<(u32, u32)> {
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
    fn run_time_nodes(&self) -> impl Iterator<Item = &Node> {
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
fn find_in_path(path: &Path, prefix: &[&str]) -> Option<(u32, u32)> {
    if path.segments.len() < prefix.len() || path.segments.iter().zip(prefix).any(|(segment, name)| segment.ident != name) {
        return None;
    }
    let last = path.segments.iter().take(prefix.len()).next_back()?;
    Some(last.ident.position())
}

/// `use std::{env, env::var}` has two places for `std::env`.
fn find_in_use(item: &ItemUse, prefix: &[&str]) -> Vec<(u32, u32)> {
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
            places.push(ident.position());
        } else if let UseTree::Path(path) = tree {
            parts.push((&path.tree, rest));
        }
    }
    places
}

#[cfg(test)]
mod tests {
    use super::RsFile;

    fn lines(source: &str) -> Vec<u32> {
        RsFile::parse(source).unwrap().uses_of(&["std", "env"]).iter().map(|(line, _)| *line).collect()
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

    #[test]
    fn panic_sites_skips_the_code_of_a_const_item() {
        let source = "\
const LIMIT: u8 = match checked() {
    Some(limit) => limit,
    None => panic!(\"the limit is out of range\"),
};

struct App;

impl App {
    const SIZE: u8 = checked().unwrap();
    fn size() -> u8 { checked().unwrap() }
}
";
        let file = RsFile::parse(source).unwrap();
        assert_eq!(file.panic_sites().map(|site| site.line).collect::<Vec<_>>(), [10]);
    }

    #[test]
    fn modules_has_the_items_of_the_file_and_then_of_each_inline_module() {
        let file = RsFile::parse("mod a { fn b() {} mod c {} }\nmod d;\nfn e() {}\n").unwrap();
        assert_eq!(file.modules().map(<[_]>::len).collect::<Vec<_>>(), [3, 2, 0]);
    }

    #[test]
    fn a_source_that_does_not_parse_is_an_error_with_its_position() {
        assert!(RsFile::parse("fn a() {}\nfn (").err().is_some_and(|error| error.starts_with("2:4: The file does not parse: ")));
    }
}
