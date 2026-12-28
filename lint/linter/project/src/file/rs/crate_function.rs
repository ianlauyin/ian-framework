use std::collections::HashMap;
use std::path::Path;

use syn::Block;
use syn::Ident;
use syn::ReturnType;
use syn::Signature;
use syn::Type;

use ian_lint_core::file::rs::function::Parent;
use ian_lint_core::file::rs::node::Node;
use ian_lint_core::file_tree::FileTree;

/// A function or a method in `src` that has a body.
pub(crate) struct CrateFunction<'a> {
    pub path: &'a Path,
    /// The type or the trait of a method.
    pub owner: Option<&'static Ident>,
    pub sig: &'static Signature,
    pub body: &'static Block,
}

pub(crate) type FunctionsByName<'a> = HashMap<&'static Ident, Vec<&'a CrateFunction<'a>>>;

impl<'a> CrateFunction<'a> {
    pub(crate) fn all(files: &'a FileTree) -> Vec<Self> {
        let mut functions = Vec::new();
        for (path, file) in files.files() {
            let Some(rs) = file.rs() else { continue };
            if !path.starts_with("src") {
                continue;
            }
            for function in rs.functions() {
                let Some(body) = function.body else { continue };
                let owner = match function.parent {
                    Parent::Module => None,
                    Parent::Trait(definition) => Some(&definition.ident),
                    Parent::Impl(block) => {
                        let Type::Path(ty) = &*block.self_ty else { continue };
                        ty.path.segments.last().map(|segment| &segment.ident)
                    }
                };
                functions.push(Self { path, owner, sig: function.sig, body });
            }
        }
        functions
    }

    /// If the return type has the type `name`, such as `Exception` in `Result<(), Exception>`.
    pub(crate) fn returns(&self, name: &str) -> bool {
        let ReturnType::Type(_, ty) = &self.sig.output else {
            return false;
        };
        Node::names_of_type(ty).any(|found| found == name)
    }

    /// The functions that a node in the body of this function calls, or gives as a value, such as `parse` in `.map(parse)`.
    ///
    /// There are no types, so a call is matched by name: a method call reaches each method with that name.
    pub(crate) fn called_functions<'b>(&self, node: &Node, by_name: &FunctionsByName<'b>) -> Vec<&'b CrateFunction<'b>> {
        let named = |name: &Ident| by_name.get(name).cloned().unwrap_or_default();
        if let Node::MethodCall(call) = node {
            let mut methods = named(&call.method);
            methods.retain(|function| function.owner.is_some());
            return methods;
        }
        let Node::Path(path) = node else {
            return Vec::new();
        };

        let mut segments = path.segments.iter().rev().map(|segment| &segment.ident);
        let mut found = segments.next().map_or_default(named);
        let Some(qualifier) = segments.next() else {
            found.retain(|function| function.owner.is_none());
            return found;
        };
        let qualifier = if qualifier == "Self" { self.owner.unwrap_or(qualifier) } else { qualifier };
        // A path through a re-export or an alias has no function with its qualifier, and then each name counts.
        if found.iter().any(|function| function.is_in(qualifier)) {
            found.retain(|function| function.is_in(qualifier));
        }
        found
    }

    /// `qualifier` is the type of a method, or the module file of a function.
    fn is_in(&self, qualifier: &Ident) -> bool {
        if let Some(owner) = self.owner {
            return owner == qualifier;
        }
        let module = if self.path.ends_with("mod.rs") { self.path.parent() } else { Some(self.path) };
        module.and_then(Path::file_stem).is_some_and(|stem| *qualifier == *stem.to_string_lossy())
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use ian_lint_core::file::File;
    use ian_lint_core::file::rs::RsFile;
    use ian_lint_core::file::rs::node::Node;
    use ian_lint_core::file_tree::FileTree;

    use super::CrateFunction;
    use super::FunctionsByName;

    use crate::file::rs::NodeExt as _;

    fn tree(files: &[(&str, &str)]) -> FileTree {
        let files = files.iter().map(|(path, source)| {
            let source = (*source).to_owned();
            let rs = RsFile::parse(&source).unwrap();
            (PathBuf::from(path), File::Rs { source, rs }.into())
        });
        FileTree { files: files.collect() }
    }

    /// The path and the name of each function that `run` in `src/run.rs` calls.
    fn called(body: &str, others: &[(&str, &str)]) -> Vec<String> {
        let run_source = format!("impl Run {{ fn run() {{ {body} }} }}");
        let mut all = vec![("src/run.rs", run_source.as_str())];
        all.extend(others);
        let files = tree(&all);
        let functions = CrateFunction::all(&files);
        let mut by_name = FunctionsByName::new();
        for function in &functions {
            by_name.entry(&function.sig.ident).or_default().push(function);
        }
        let run = functions.iter().find(|function| function.sig.ident == "run").unwrap();
        let called = Node::of_block(run.body).into_iter().flat_map(|node| run.called_functions(&node, &by_name));
        called.map(|function| format!("{} {}", function.path.display(), function.sig.ident)).collect()
    }

    #[test]
    fn all_has_each_function_in_src_with_a_body_and_its_owner() {
        let files = tree(&[("src/a.rs", "fn a() {}\nimpl B { fn c() {} }\ntrait D { fn e(); fn f() {} }"), ("tests/g.rs", "fn g() {}")]);
        let functions: Vec<_> = CrateFunction::all(&files)
            .iter()
            .map(|function| (function.owner.map(ToString::to_string), function.sig.ident.to_string()))
            .collect();
        let expected = [(None, "a"), (Some("B"), "c"), (Some("D"), "f")];
        assert_eq!(functions, expected.map(|(owner, name)| (owner.map(str::to_owned), name.to_owned())));
    }

    #[test]
    fn returns_reads_the_type_at_each_depth() {
        let files = tree(&[("src/a.rs", "fn a() -> Result<(), exception::Exception> {}\nfn b() -> u8 {}\nfn c() {}")]);
        let returns: Vec<_> = CrateFunction::all(&files).iter().map(|function| function.returns("Exception")).collect();
        assert_eq!(returns, [true, false, false]);
    }

    #[test]
    fn a_name_with_no_qualifier_calls_only_a_free_function() {
        let files = [("src/a.rs", "fn open() {}\nimpl A { fn open() {} }")];
        assert_eq!(called("open();", &files), ["src/a.rs open"]);
        assert_eq!(called("list.map(open);", &files), ["src/a.rs open"]);
    }

    #[test]
    fn a_method_call_reaches_each_method_with_the_name() {
        let files = [("src/a.rs", "fn open() {}\nimpl A { fn open() {} }"), ("src/b.rs", "impl B { fn open() {} }")];
        assert_eq!(called("a.open();", &files), ["src/a.rs open", "src/b.rs open"]);
    }

    #[test]
    fn a_qualifier_is_the_module_file_or_the_type() {
        let files = [("src/a.rs", "fn open() {}"), ("src/b/mod.rs", "fn open() {}"), ("src/c.rs", "impl Run { fn open() {} }")];
        assert_eq!(called("a::open();", &files), ["src/a.rs open"]);
        assert_eq!(called("b::open();", &files), ["src/b/mod.rs open"]);
        assert_eq!(called("Self::open();", &files), ["src/c.rs open"]);
        assert_eq!(called("alias::open();", &files), ["src/a.rs open", "src/b/mod.rs open", "src/c.rs open"]);
    }
}
