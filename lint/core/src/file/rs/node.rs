use syn::Attribute;
use syn::Block;
use syn::Expr;
use syn::ExprBlock;
use syn::ExprCall;
use syn::ExprIndex;
use syn::ExprMethodCall;
use syn::File;
use syn::Ident;
use syn::ImplItemConst;
use syn::Item;
use syn::ItemConst;
use syn::ItemMod;
use syn::ItemUse;
use syn::Macro;
use syn::Path;
use syn::PathSegment;
use syn::Stmt;
use syn::Token;
use syn::Type;
use syn::parse::Parser as _;
use syn::punctuated::Punctuated;
use syn::visit;
use syn::visit::Visit;

/// A part of the syntax tree that a rule reads. A node of a part is before the nodes of the code in that part.
#[derive(Clone, Copy)]
pub enum Node {
    /// The items of the file, or of an inline module. The first node of a file has the items of the file.
    Items(&'static [Item]),
    Attribute(&'static Attribute, Owner),
    /// A `use` item. Its tree gives no `Path` node.
    Use(&'static ItemUse),
    Path(&'static Path),
    Call(&'static ExprCall),
    MethodCall(&'static ExprMethodCall),
    Index(&'static ExprIndex),
    /// `args` has the arguments as expressions with commas between them. When that fails, it has them as statements.
    /// When the two fail, it is empty. The nodes of `args` come after this node.
    Macro {
        mac: &'static Macro,
        args: &'static [Stmt],
    },
    /// A `const` item. The number is the count of the nodes after this node that are in the item.
    Const(usize),
}

/// The code that an attribute is on.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Owner {
    Mod,
    /// A block expression: `#[attr] { ... }`.
    Block,
    Other,
}

impl Node {
    /// The nodes of a tree that `syn` gave. The tree is the file after `extract_tests`.
    pub(super) fn of_file(file: &'static File) -> Vec<Self> {
        let mut collector = Collector::default();
        collector.visit_file(file);
        collector.nodes
    }

    pub fn of_type(ty: &'static Type) -> Vec<Self> {
        let mut collector = Collector::default();
        collector.visit_type(ty);
        collector.nodes
    }

    /// The name of each path at each depth of a type: `Vec`, `Option`, and `u8` for `Vec<Option<u8>>`.
    pub fn names_of_type(ty: &'static Type) -> impl Iterator<Item = &'static Ident> {
        Self::of_type(ty).into_iter().filter_map(|node| node.last_segment()).map(|segment| &segment.ident)
    }

    /// The last segment of a path, such as `Json<Item>` in `axum::Json<Item>`.
    pub fn last_segment(&self) -> Option<&'static PathSegment> {
        if let Self::Path(path) = self { path.segments.last() } else { None }
    }
}

/// The only pass over the syntax tree. Each rule reads the nodes that it collects.
#[derive(Default)]
pub struct Collector {
    pub nodes: Vec<Node>,
}

impl Collector {
    fn attribute(&mut self, attr: &'static Attribute, owner: Owner) {
        self.nodes.push(Node::Attribute(attr, owner));
        visit::visit_attribute(self, attr);
    }

    fn constant(&mut self, visit: impl FnOnce(&mut Self)) {
        let at = self.nodes.len();
        self.nodes.push(Node::Const(0));
        visit(self);
        let count = self.nodes.len() - at - 1;
        if let Some(node) = self.nodes.get_mut(at) {
            *node = Node::Const(count);
        }
    }
}

impl Visit<'static> for Collector {
    fn visit_file(&mut self, file: &'static File) {
        self.nodes.push(Node::Items(&file.items));
        visit::visit_file(self, file);
    }

    fn visit_item_mod(&mut self, module: &'static ItemMod) {
        for attr in &module.attrs {
            self.attribute(attr, Owner::Mod);
        }
        self.visit_visibility(&module.vis);
        if let Some((_, items)) = &module.content {
            self.nodes.push(Node::Items(items));
            for item in items {
                self.visit_item(item);
            }
        }
    }

    fn visit_item_use(&mut self, item: &'static ItemUse) {
        for attr in &item.attrs {
            self.visit_attribute(attr);
        }
        self.visit_visibility(&item.vis);
        self.nodes.push(Node::Use(item));
    }

    fn visit_item_const(&mut self, item: &'static ItemConst) {
        self.constant(|collector| visit::visit_item_const(collector, item));
    }

    fn visit_impl_item_const(&mut self, item: &'static ImplItemConst) {
        self.constant(|collector| visit::visit_impl_item_const(collector, item));
    }

    fn visit_attribute(&mut self, attr: &'static Attribute) {
        self.attribute(attr, Owner::Other);
    }

    fn visit_path(&mut self, path: &'static Path) {
        self.nodes.push(Node::Path(path));
        visit::visit_path(self, path);
    }

    fn visit_expr_block(&mut self, block: &'static ExprBlock) {
        for attr in &block.attrs {
            self.attribute(attr, Owner::Block);
        }
        self.visit_block(&block.block);
    }

    fn visit_expr_call(&mut self, call: &'static ExprCall) {
        self.nodes.push(Node::Call(call));
        visit::visit_expr_call(self, call);
    }

    fn visit_expr_method_call(&mut self, call: &'static ExprMethodCall) {
        self.nodes.push(Node::MethodCall(call));
        visit::visit_expr_method_call(self, call);
    }

    fn visit_expr_index(&mut self, index: &'static ExprIndex) {
        self.nodes.push(Node::Index(index));
        visit::visit_expr_index(self, index);
    }

    fn visit_macro(&mut self, mac: &'static Macro) {
        let args: Vec<Stmt> = if let Ok(exprs) = Punctuated::<Expr, Token![,]>::parse_terminated.parse2(mac.tokens.clone()) {
            exprs.into_iter().map(|expr| Stmt::Expr(expr, None)).collect()
        } else {
            Block::parse_within.parse2(mac.tokens.clone()).unwrap_or_default()
        };
        // Leaked for the same reason as the tree of the file.
        let args: &'static [Stmt] = args.leak();
        self.nodes.push(Node::Macro { mac, args });
        visit::visit_macro(self, mac);
        for stmt in args {
            self.visit_stmt(stmt);
        }
    }
}

#[cfg(test)]
mod tests {
    use syn::Item;

    use super::Node;
    use super::Owner;

    /// The kind of each node of a file.
    fn kinds(source: &str) -> Vec<String> {
        let file = Box::leak(Box::new(syn::parse_file(source).unwrap()));
        let kind = |node: &Node| match node {
            Node::Items(items) => format!("items {}", items.len()),
            Node::Attribute(_, Owner::Mod) => "attribute of a mod".to_owned(),
            Node::Attribute(_, Owner::Block) => "attribute of a block".to_owned(),
            Node::Attribute(_, Owner::Other) => "attribute".to_owned(),
            Node::Use(_) => "use".to_owned(),
            Node::Path(path) => format!("path {}", path.segments.last().unwrap().ident),
            Node::Call(_) => "call".to_owned(),
            Node::MethodCall(call) => format!("method {}", call.method),
            Node::Index(_) => "index".to_owned(),
            Node::Macro { args, .. } => format!("macro {}", args.len()),
            Node::Const(count) => format!("const {count}"),
        };
        Node::of_file(file).iter().map(kind).collect()
    }

    #[test]
    fn a_node_of_a_part_is_before_the_nodes_of_the_code_in_it() {
        assert_eq!(
            kinds("use a::b;\nmod c { fn d() { e(f[0]).g(); } }\n"),
            ["items 2", "use", "items 1", "method g", "call", "path e", "index", "path f"]
        );
    }

    #[test]
    fn a_const_node_has_the_count_of_the_nodes_in_it() {
        assert_eq!(kinds("const A: B = c();\nfn d() { e; }\n"), ["items 2", "const 3", "path B", "call", "path c", "path e"]);
    }

    #[test]
    fn the_arguments_of_a_macro_are_expressions_or_statements() {
        assert_eq!(kinds("fn a() { b!(c, d); }"), ["items 1", "macro 2", "path b", "path c", "path d"]);
        assert_eq!(kinds("fn a() { b! { let c = d; e } }"), ["items 1", "macro 2", "path b", "path d", "path e"]);
        assert_eq!(kinds("fn a() { b!(c => d); }"), ["items 1", "macro 0", "path b"]);
    }

    #[test]
    fn an_attribute_has_the_kind_of_its_owner() {
        let owners = kinds("#[a] mod b {}\n#[c] fn d() { #[e] { } }\n");
        assert_eq!(owners, ["items 2", "attribute of a mod", "path a", "items 0", "attribute", "path c", "attribute of a block", "path e"]);
    }

    #[test]
    fn names_of_type_has_the_paths_at_each_depth() {
        let file = Box::leak(Box::new(syn::parse_file("type A = std::vec::Vec<Option<u8>>;").unwrap()));
        let [Item::Type(item)] = file.items.as_slice() else { panic!("the source has one type") };
        assert_eq!(Node::of_type(&item.ty).len(), 3);
        assert!(Node::names_of_type(&item.ty).eq(["Vec", "Option", "u8"]));
    }

    #[test]
    fn last_segment_is_only_of_a_path() {
        let file = Box::leak(Box::new(syn::parse_file("fn a() { b::c(); }").unwrap()));
        let segments: Vec<_> = Node::of_file(file).iter().map(|node| node.last_segment().map(|segment| segment.ident.to_string())).collect();
        assert_eq!(segments, [None, None, Some("c".to_owned())]);
    }
}
