pub(crate) mod crate_function;
pub(crate) mod serde;

use std::collections::BTreeMap;
use std::path::Path;
use std::path::PathBuf;

use syn::Attribute;
use syn::Block;
use syn::Expr;
use syn::ExprLit;
use syn::Field;
use syn::Fields;
use syn::Ident;
use syn::Item;
use syn::ItemEnum;
use syn::ItemFn;
use syn::ItemStruct;
use syn::Lit;
use syn::PathArguments;
use syn::UseTree;
use syn::visit::Visit as _;

use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file::rs::node::Collector;
use ian_lint_core::file::rs::node::Node;

#[derive(Clone, Copy)]
pub(crate) enum TypeItem {
    Struct(&'static ItemStruct),
    Enum(&'static ItemEnum),
}

impl TypeItem {
    pub(crate) const fn ident(self) -> &'static Ident {
        match self {
            Self::Struct(item) => &item.ident,
            Self::Enum(item) => &item.ident,
        }
    }

    pub(crate) fn attrs(self) -> &'static [Attribute] {
        match self {
            Self::Struct(item) => &item.attrs,
            Self::Enum(item) => &item.attrs,
        }
    }

    /// The fields of the struct, or the fields of each variant of the enum.
    pub(crate) fn fields(self) -> Vec<&'static Field> {
        match self {
            Self::Struct(item) => item.fields.iter().collect(),
            Self::Enum(item) => item.variants.iter().flat_map(|variant| &variant.fields).collect(),
        }
    }

    /// An enum with only unit variants. Its JSON is a value with no keys.
    pub(crate) fn is_unit_enum(self) -> bool {
        matches!(self, Self::Enum(item) if item.variants.iter().all(|variant| matches!(variant.fields, Fields::Unit)))
    }
}

pub(crate) trait RsFileExt {
    /// The items at the top level of the file.
    fn items(&self) -> &'static [Item];

    /// The `async` functions at the top level of the file. In a route file, they are the handlers.
    fn handlers(&self) -> impl Iterator<Item = &'static ItemFn>;

    /// The structs and the enums at the top level of the file.
    fn types(&self) -> impl Iterator<Item = TypeItem>;

    /// The struct or the enum `name` at the top level of the file.
    fn find_type<T: ?Sized>(&self, name: &T) -> Option<TypeItem>
    where
        Ident: PartialEq<T>;

    /// The files that can have the definition of `name`, if the file imports it from the crate: `src/view/client.rs` and
    /// `src/view/client/mod.rs` for `use crate::view::client::Client;`.
    fn imported_paths(&self, name: &Ident) -> Vec<PathBuf>;

    /// The methods of each path in `.route("/path", get(a).post(b))`.
    fn methods_by_route(&self) -> BTreeMap<String, Vec<String>>;
}

impl RsFileExt for RsFile {
    fn items(&self) -> &'static [Item] {
        if let Some(Node::Items(items)) = self.nodes.first() { items } else { &[] }
    }

    fn handlers(&self) -> impl Iterator<Item = &'static ItemFn> {
        self.items().iter().filter_map(|item| {
            if let Item::Fn(function) = item
                && function.sig.asyncness.is_some()
            {
                Some(function)
            } else {
                None
            }
        })
    }

    fn types(&self) -> impl Iterator<Item = TypeItem> {
        self.items().iter().filter_map(|item| {
            if let Item::Struct(item) = item {
                Some(TypeItem::Struct(item))
            } else if let Item::Enum(item) = item {
                Some(TypeItem::Enum(item))
            } else {
                None
            }
        })
    }

    fn find_type<T: ?Sized>(&self, name: &T) -> Option<TypeItem>
    where
        Ident: PartialEq<T>,
    {
        self.types().find(|item| *item.ident() == *name)
    }

    fn imported_paths(&self, name: &Ident) -> Vec<PathBuf> {
        let uses = self.items().iter().filter_map(|item| if let Item::Use(item) = item { Some(&item.tree) } else { None });
        // Each entry is a part of a `use` tree, and the module that the part is in.
        let mut parts: Vec<_> = uses.map(|tree| (tree, PathBuf::new())).collect();
        while let Some((tree, module)) = parts.pop() {
            match tree {
                UseTree::Path(path) => parts.push((&path.tree, module.join(path.ident.to_string()))),
                UseTree::Group(group) => parts.extend(group.items.iter().map(|part| (part, module.clone()))),
                UseTree::Name(import) if import.ident == *name => {
                    let Ok(module) = module.strip_prefix("crate") else { return Vec::new() };
                    let module = Path::new("src").join(module);
                    return vec![module.with_extension("rs"), module.join("mod.rs")];
                }
                UseTree::Name(_) | UseTree::Rename(_) | UseTree::Glob(_) => {}
            }
        }
        Vec::new()
    }

    fn methods_by_route(&self) -> BTreeMap<String, Vec<String>> {
        let mut methods_by_route: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for node in &self.nodes {
            let Node::MethodCall(route_call) = node else { continue };
            if route_call.method != "route" {
                continue;
            }
            let mut arguments = route_call.args.iter();
            let Some(Expr::Lit(ExprLit { lit: Lit::Str(route_url), .. })) = arguments.next() else { continue };
            let Some(method_router) = arguments.next() else { continue };
            // `get` of `get(a)` and `routing::get(a)`, and `post` of `get(a).post(b)`.
            let methods = Node::of_expr(method_router).into_iter().filter_map(|handler_node| {
                let name = if let Node::Call(call) = handler_node
                    && let Expr::Path(function) = &*call.func
                {
                    function.path.segments.last()?.ident.to_string()
                } else if let Node::MethodCall(call) = handler_node {
                    call.method.to_string()
                } else {
                    return None;
                };
                matches!(name.as_str(), "get" | "post" | "put" | "delete" | "patch").then_some(name)
            });
            methods_by_route.entry(route_url.value()).or_default().extend(methods);
        }
        methods_by_route
    }
}

pub(crate) trait NodeExt: Sized {
    /// The nodes of one expression.
    fn of_expr(expr: &'static Expr) -> Vec<Self>;

    /// The nodes of one block, such as the body of a function.
    fn of_block(block: &'static Block) -> Vec<Self>;

    /// The nodes of the arguments of one path segment, such as `<Vec<Item>>` in `Json<Vec<Item>>`.
    fn of_arguments(arguments: &'static PathArguments) -> Vec<Self>;
}

impl NodeExt for Node {
    fn of_expr(expr: &'static Expr) -> Vec<Self> {
        let mut collector = Collector::default();
        collector.visit_expr(expr);
        collector.nodes
    }

    fn of_block(block: &'static Block) -> Vec<Self> {
        let mut collector = Collector::default();
        collector.visit_block(block);
        collector.nodes
    }

    fn of_arguments(arguments: &'static PathArguments) -> Vec<Self> {
        let mut collector = Collector::default();
        collector.visit_path_arguments(arguments);
        collector.nodes
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use syn::Expr;
    use syn::Ident;
    use syn::Item;

    use ian_lint_core::file::rs::RsFile;
    use ian_lint_core::file::rs::node::Node;

    use super::NodeExt as _;
    use super::RsFileExt as _;
    use super::TypeItem;

    #[test]
    fn items_are_only_those_at_the_top_level() {
        assert_eq!(RsFile::parse("fn a() {}\nmod b { fn c() {} }").unwrap().items().len(), 2);
        assert!(RsFile::parse("").unwrap().items().is_empty());
    }

    #[test]
    fn find_type_finds_a_struct_or_an_enum_at_the_top_level() {
        let file = RsFile::parse("struct A;\nenum B {}\ntype C = A;\nmod d { struct E; }").unwrap();
        assert!(matches!(file.find_type("A"), Some(TypeItem::Struct(_))));
        assert!(matches!(file.find_type("B"), Some(TypeItem::Enum(_))));
        assert!(file.find_type("C").is_none());
        assert!(file.find_type("E").is_none());
    }

    #[test]
    fn handlers_are_the_async_functions_at_the_top_level() {
        let file = RsFile::parse("async fn a() {}\nfn b() {}\nmod c { async fn d() {} }\nimpl E { async fn f() {} }").unwrap();
        assert!(file.handlers().map(|handler| &handler.sig.ident).eq(["a"]));
    }

    #[test]
    fn fields_and_is_unit_enum_read_the_struct_or_each_variant() {
        let file = RsFile::parse("struct A { a: u8, b: u8 }\nenum B { C, D }\nenum E { F(u8), G { h: u8 }, I }\nenum J {}").unwrap();
        let types: Vec<_> = file.types().map(|item| (item.fields().len(), item.is_unit_enum())).collect();
        assert_eq!(types, [(2, false), (0, true), (2, false), (0, true)]);
    }

    #[test]
    fn imported_paths_are_the_two_files_that_a_module_can_have() {
        let file = RsFile::parse("use crate::view::{client::{Client, Team as Group}, Plan};\nuse other::Item;").unwrap();
        let paths = |name: &str| file.imported_paths(&syn::parse_str::<Ident>(name).unwrap());
        assert_eq!(paths("Client"), [Path::new("src/view/client.rs"), Path::new("src/view/client/mod.rs")]);
        assert_eq!(paths("Plan"), [Path::new("src/view.rs"), Path::new("src/view/mod.rs")]);
        for name in ["Team", "Group", "Item", "Missing"] {
            assert!(paths(name).is_empty(), "{name}");
        }
    }

    #[test]
    fn methods_by_route_has_the_methods_of_each_path() {
        let source = "fn a() { Router::new().route(\"/a\", get(b).post(c)).route(\"/b\", routing::put(d)).route(\"/a\", delete(e)).route(PATH, get(f)); }";
        let methods_by_route = RsFile::parse(source).unwrap().methods_by_route();
        assert_eq!(methods_by_route.keys().collect::<Vec<_>>(), ["/a", "/b"]);
        let mut methods = methods_by_route["/a"].clone();
        methods.sort();
        assert_eq!(methods, ["delete", "get", "post"]);
        assert_eq!(methods_by_route["/b"], ["put"]);
    }

    /// The last segment of each path in `nodes`.
    fn names(nodes: &[Node]) -> Vec<String> {
        nodes.iter().filter_map(Node::last_segment).map(|segment| segment.ident.to_string()).collect()
    }

    #[test]
    fn the_nodes_of_a_part_are_only_those_in_the_part() {
        let file = RsFile::parse("fn a() { b::c(d); e }").unwrap();
        let [Item::Fn(function)] = file.items() else { panic!("the source has one function") };
        assert_eq!(names(&Node::of_block(&function.block)), ["c", "d", "e"]);
        let expr: &'static Expr = Box::leak(Box::new(syn::parse_str("f(g)").unwrap()));
        assert_eq!(names(&Node::of_expr(expr)), ["f", "g"]);
    }

    #[test]
    fn of_arguments_does_not_have_the_segment_itself() {
        let expr: &'static Expr = Box::leak(Box::new(syn::parse_str("Json::<Vec<Item>>").unwrap()));
        let segment = Node::of_expr(expr).iter().find_map(Node::last_segment).unwrap();
        assert_eq!(names(&Node::of_arguments(&segment.arguments)), ["Vec", "Item"]);
    }
}
