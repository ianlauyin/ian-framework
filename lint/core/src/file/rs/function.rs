use syn::Block;
use syn::ImplItem;
use syn::Item;
use syn::ItemImpl;
use syn::ItemTrait;
use syn::Signature;
use syn::TraitItem;
use syn::spanned::Spanned;

/// A function or a method.
pub struct Function {
    pub parent: Parent,
    pub sig: &'static Signature,
    /// `None` for a trait method with no default body.
    pub body: Option<&'static Block>,
    /// The full function, for its position. `span` reads each token, so call it only when it is necessary.
    pub item: &'static dyn Spanned,
}

/// The item that has the function.
#[derive(Clone, Copy)]
pub enum Parent {
    Module,
    Impl(&'static ItemImpl),
    Trait(&'static ItemTrait),
}

impl Function {
    /// The function of an item, or each method of an `impl` or a trait.
    pub(super) fn of_item(item: &'static Item) -> Vec<Self> {
        if let Item::Fn(function) = item {
            return vec![Self {
                parent: Parent::Module,
                sig: &function.sig,
                body: Some(&function.block),
                item: function,
            }];
        }
        let mut methods = Vec::new();
        if let Item::Impl(block) = item {
            for member in &block.items {
                if let ImplItem::Fn(method) = member {
                    methods.push(Self {
                        parent: Parent::Impl(block),
                        sig: &method.sig,
                        body: Some(&method.block),
                        item: method,
                    });
                }
            }
        } else if let Item::Trait(definition) = item {
            for member in &definition.items {
                if let TraitItem::Fn(method) = member {
                    methods.push(Self {
                        parent: Parent::Trait(definition),
                        sig: &method.sig,
                        body: method.default.as_ref(),
                        item: method,
                    });
                }
            }
        }
        methods
    }
}

#[cfg(test)]
mod tests {
    use super::Function;
    use super::Parent;

    use crate::file::rs::RsFile;

    #[test]
    fn of_item_gives_each_function_with_its_parent_and_its_body() {
        let source = "\
fn free() {}
impl Store { const A: u8 = 1; fn open(&self) {} }
trait Reader { fn next(&self); fn all(&self) {} }
mod inner { fn nested() {} }
";
        let file = RsFile::parse(source).unwrap();
        let found: Vec<_> = file
            .modules()
            .flatten()
            .flat_map(Function::of_item)
            .map(|function| {
                let parent = match function.parent {
                    Parent::Module => "module",
                    Parent::Impl(_) => "impl",
                    Parent::Trait(_) => "trait",
                };
                (function.sig.ident.to_string(), parent, function.body.is_some())
            })
            .collect();
        let expected = [
            ("free", "module", true),
            ("open", "impl", true),
            ("next", "trait", false),
            ("all", "trait", true),
            ("nested", "module", true),
        ];
        assert_eq!(found, expected.map(|(name, parent, has_body)| (name.to_owned(), parent, has_body)));
    }
}
