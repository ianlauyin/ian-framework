use syn::Attribute;
use syn::Block;
use syn::Expr;
use syn::ExprBlock;
use syn::ExprCall;
use syn::ExprIndex;
use syn::ExprMethodCall;
use syn::File;
use syn::ImplItemConst;
use syn::Item;
use syn::ItemConst;
use syn::ItemMod;
use syn::ItemUse;
use syn::Macro;
use syn::Path;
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
        let mut collector = Collector { nodes: Vec::new() };
        collector.visit_file(file);
        collector.nodes
    }

    pub fn of_type(ty: &'static Type) -> Vec<Self> {
        let mut collector = Collector { nodes: Vec::new() };
        collector.visit_type(ty);
        collector.nodes
    }

    pub fn of_expr(expr: &'static Expr) -> Vec<Self> {
        let mut collector = Collector { nodes: Vec::new() };
        collector.visit_expr(expr);
        collector.nodes
    }
}

/// The only pass over the syntax tree. Each rule reads the nodes that it collects.
struct Collector {
    nodes: Vec<Node>,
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
