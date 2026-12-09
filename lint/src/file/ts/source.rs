use std::iter;
use std::path::{Path, PathBuf};

use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_semantic::SemanticBuilder;
use oxc_span::{SourceType, Span};

use crate::diagnostic::{Diagnostic, line_column};
use crate::file::ts::comment::Comment;
use crate::file::ts::function::Function;
use crate::file::ts::kind::Kind;
use crate::file::ts::node::{Node, NodeIndex};
use crate::rule::Rule;

pub struct TsFile<'a> {
    /// The root of the file tree. A rule that reads the file system joins it to a path.
    pub root: &'a Path,
    /// The path of the file, relative to the root.
    pub path: &'a Path,
    pub source: &'a str,
    pub(crate) srcs: &'a [PathBuf],
    pub comments: Vec<Comment<'a>>,
    /// All nodes of the tree, in the order of the source: a node is before the nodes in it. The first node is the
    /// program. A rule for one kind of node loops over them.
    pub nodes: Vec<Node<'a>>,
}

impl<'a> TsFile<'a> {
    /// Only the files of this folder use the parser: the rules read the result.
    /// The error starts with the line and the column.
    pub fn parse(
        root: &'a Path,
        path: &'a Path,
        source: &'a str,
        srcs: &'a [PathBuf],
    ) -> Result<Self, String> {
        let source_type = SourceType::from_path(path)
            .map_err(|error| format!(" The file is not TypeScript: {error}"))?;
        let allocator = Allocator::default();
        let parsed = Parser::new(&allocator, source, source_type).parse();
        if let Some(error) = parsed.diagnostics.errors().next() {
            let offset = error.labels.first().map_or(0, |label| label.offset());
            let (line, column) = line_column(source, offset);
            return Err(format!("{line}:{column}: The file does not parse: {error}"));
        }
        let semantic = SemanticBuilder::new()
            .with_build_nodes(true)
            .build(&parsed.program)
            .semantic;
        let comments = semantic
            .comments()
            .iter()
            .map(|comment| Comment::new(source, comment))
            .collect();
        let nodes = semantic
            .nodes()
            .iter()
            .map(|node| Node::new(source, &semantic, node))
            .collect();
        Ok(Self {
            root,
            path,
            source,
            srcs,
            comments,
            nodes,
        })
    }

    pub fn name(&self) -> &'a str {
        self.path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("")
    }

    pub fn text(&self, span: Span) -> &'a str {
        self.source
            .get(span.start as usize..span.end as usize)
            .unwrap_or_default()
    }

    pub fn kind(&self, index: NodeIndex) -> &Kind<'a> {
        self.nodes
            .get(index)
            .map_or(&Kind::Other, |node| &node.kind)
    }

    pub fn span(&self, index: NodeIndex) -> Span {
        self.nodes.get(index).map_or_default(|node| node.span)
    }

    /// The nodes directly in the node at `index`, in the order of the source.
    pub fn children(&self, index: NodeIndex) -> impl Iterator<Item = (NodeIndex, &Node<'a>)> {
        let descendants = self
            .nodes
            .iter()
            .enumerate()
            .skip(index + 1)
            .take_while(move |(_, node)| node.parent >= Some(index));
        descendants.filter(move |(_, node)| node.parent == Some(index))
    }

    /// The nodes around the node at `index`: its parent first, the program last.
    pub fn ancestors(&self, index: NodeIndex) -> impl Iterator<Item = NodeIndex> + Clone {
        let parent = |child: NodeIndex| self.nodes.get(child)?.parent;
        iter::successors(parent(index), move |ancestor| parent(*ancestor))
    }

    /// The top-level `function`, `class`, `const` and `let` declarations, and if each is exported with `export`.
    pub fn declarations(&self) -> impl Iterator<Item = (NodeIndex, &Node<'a>, bool)> {
        self.children(0).filter_map(|(index, node)| {
            if matches!(node.kind, Kind::Export) {
                self.children(index)
                    .next()
                    .map(|(declaration, exported)| (declaration, exported, true))
            } else {
                Some((index, node, false))
            }
        })
    }

    /// The exported classes with only `static` members.
    pub fn function_groups(&self) -> impl Iterator<Item = (NodeIndex, &Node<'a>)> {
        let is_static = |member: &Node| {
            matches!(
                member.kind,
                Kind::ClassMethod {
                    is_static: true,
                    ..
                } | Kind::ClassProperty {
                    is_static: true,
                    ..
                }
            )
        };
        self.declarations()
            .filter(move |(index, node, exported)| {
                *exported
                    && matches!(node.kind, Kind::Class { .. })
                    && self.members(*index).next().is_some()
                    && self.members(*index).all(is_static)
            })
            .map(|(index, node, _)| (index, node))
    }

    /// The members of the class at `class`.
    pub fn members(&self, class: NodeIndex) -> impl Iterator<Item = &Node<'a>> {
        let bodies = self
            .children(class)
            .filter(|(_, node)| matches!(node.kind, Kind::ClassBody));
        bodies
            .flat_map(|(body, _)| self.children(body))
            .map(|(_, member)| member)
    }

    /// The expression at `index`, without the parentheses around it.
    pub fn without_parentheses(&self, mut index: NodeIndex) -> NodeIndex {
        while let Kind::Parenthesized { inner } = self.kind(index) {
            index = *inner;
        }
        index
    }

    /// The expression at `index`, without the parentheses and the type casts around it.
    pub fn inner_expression(&self, mut index: NodeIndex) -> NodeIndex {
        while let Kind::Parenthesized { inner }
        | Kind::TypeCast { inner }
        | Kind::TypeAssertion { inner } = self.kind(index)
        {
            index = *inner;
        }
        index
    }

    /// The function that is the value of the expression at `index`. Parentheses around it are ignored.
    pub fn function(&self, index: NodeIndex) -> Option<&Function<'a>> {
        let Kind::Function(function) = self.kind(self.without_parentheses(index)) else {
            return None;
        };
        Some(function)
    }

    /// The name, when the expression at `index` is a name.
    pub fn identifier_name(&self, index: NodeIndex) -> Option<&'a str> {
        let Kind::Identifier { name, .. } = self.kind(index) else {
            return None;
        };
        Some(name)
    }

    /// The places that read or write the name that the node at `declaration` declares.
    pub fn uses(&self, declaration: NodeIndex) -> Vec<Span> {
        let is_use = |node: &&Node| matches!(node.kind, Kind::Identifier { declaration: Some(declared), .. } if declared == declaration);
        self.nodes
            .iter()
            .filter(is_use)
            .map(|node| node.span)
            .collect()
    }

    /// A diagnostic of `rule` at the start of `span`.
    pub fn diagnostic(
        &self,
        rule: Rule,
        span: Span,
        problem: impl Into<String>,
        fix: impl Into<String>,
    ) -> Diagnostic {
        Diagnostic::at_offset(self.path, self.source, span.start, rule, problem, fix)
    }
}

pub const fn class_name<'a>(class: &Node<'a>) -> &'a str {
    if let Kind::Class {
        name: Some(name), ..
    } = class.kind
    {
        name
    } else {
        "The class"
    }
}
