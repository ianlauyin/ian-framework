use proc_macro2::LineColumn;
use syn::Expr;
use syn::ExprCall;
use syn::ExprMethodCall;
use syn::Ident;
use syn::Macro;
use syn::spanned::Spanned as _;

use crate::file::rs::node::Node;

const METHODS: &[&str] = &["unwrap", "expect", "unwrap_err", "expect_err", "unwrap_unchecked"];
const MACROS: &[&str] = &["panic", "unreachable", "todo", "unimplemented", "assert", "assert_eq", "assert_ne"];
const PROCESS_FUNCTIONS: &[&str] = &["exit", "abort"];

#[derive(Debug, PartialEq, Eq)]
pub enum PanicCause {
    /// The name as the code has it: `unwrap`, `panic!`, or `process::exit`.
    Call(String),
    Index,
}

/// Code that can stop the process.
pub struct PanicSite {
    pub at: LineColumn,
    pub cause: PanicCause,
}

impl PanicSite {
    pub(super) fn of_node(node: &Node) -> Option<Self> {
        match node {
            Node::MethodCall(call) => Self::of_method_call(call),
            Node::Call(call) => Self::of_path_call(call),
            Node::Macro { mac, .. } => Self::of_macro(mac),
            Node::Index(index) => Some(Self {
                at: index.index.span().start(),
                cause: PanicCause::Index,
            }),
            Node::Items(_) | Node::Attribute(..) | Node::Use(_) | Node::Path(_) | Node::Const(_) => None,
        }
    }

    /// `value.unwrap()`.
    fn of_method_call(call: &ExprMethodCall) -> Option<Self> {
        let method = &call.method;
        METHODS.iter().any(|other| method == other).then(|| Self::call(method, method.to_string()))
    }

    /// `Option::unwrap(value)` and `process::exit(1)`.
    fn of_path_call(call: &ExprCall) -> Option<Self> {
        let Expr::Path(function) = &*call.func else { return None };
        let mut names = function.path.segments.iter().rev().map(|segment| &segment.ident);
        let name = names.next()?;
        let owner = names.next()?;
        let forbidden = if owner == "process" { PROCESS_FUNCTIONS } else { METHODS };
        forbidden.iter().any(|other| name == other).then(|| Self::call(name, format!("{owner}::{name}")))
    }

    /// `panic!()`.
    fn of_macro(mac: &Macro) -> Option<Self> {
        let name = &mac.path.segments.last()?.ident;
        MACROS.iter().any(|other| name == other).then(|| Self::call(name, format!("{name}!")))
    }

    fn call(name: &Ident, text: String) -> Self {
        Self {
            at: name.span().start(),
            cause: PanicCause::Call(text),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PanicCause;

    use crate::file::rs::RsFile;

    /// The line and the name of each site. The name of an index is `[]`.
    fn sites(source: &str) -> Vec<(usize, String)> {
        let file = RsFile::parse(source).unwrap();
        file.panic_sites()
            .map(|site| {
                let name = match site.cause {
                    PanicCause::Call(name) => name,
                    PanicCause::Index => "[]".to_owned(),
                };
                (site.at.line, name)
            })
            .collect()
    }

    fn assert_sites(source: &str, expected: &[(usize, &str)]) {
        let expected: Vec<_> = expected.iter().map(|(line, name)| (*line, (*name).to_owned())).collect();
        assert_eq!(sites(source), expected);
    }

    #[test]
    fn a_method_a_macro_and_an_index_are_found() {
        let source = "\
fn run(value: Option<u8>) -> u8 {
    let first = value.unwrap();
    let second = value.expect(\"a value\");
    if first > second {
        panic!(\"order\");
    }
    match first {
        0 => unreachable!(),
        1 => todo!(),
        _ => vec![value.unwrap()][0],
    }
}
";
        assert_sites(source, &[(2, "unwrap"), (3, "expect"), (5, "panic!"), (8, "unreachable!"), (9, "todo!"), (10, "[]"), (10, "unwrap")]);
    }

    #[test]
    fn a_slice_and_unimplemented_are_found() {
        let source = "fn run(list: &[u8]) -> &[u8] {\n    if list.is_empty() {\n        unimplemented!();\n    }\n    &list[1..]\n}\n";
        assert_sites(source, &[(3, "unimplemented!"), (5, "[]")]);
    }

    #[test]
    fn an_assert_a_path_call_and_a_process_exit_are_found() {
        let source = "\
fn run(value: Option<u8>, result: Result<u8, u8>) -> u8 {
    assert!(value.is_some());
    assert_eq!(value, Some(1));
    assert_ne!(value, None);
    let _ = result.unwrap_err();
    let _ = result.expect_err(\"an error\");
    let _ = unsafe { value.unwrap_unchecked() };
    let _ = Option::unwrap(value);
    if value.is_none() {
        std::process::exit(1);
    }
    process::abort()
}
";
        assert_sites(
            source,
            &[
                (2, "assert!"),
                (3, "assert_eq!"),
                (4, "assert_ne!"),
                (5, "unwrap_err"),
                (6, "expect_err"),
                (7, "unwrap_unchecked"),
                (8, "Option::unwrap"),
                (10, "process::exit"),
                (12, "process::abort"),
            ],
        );
    }

    #[test]
    fn code_that_cannot_panic_is_not_found() {
        let source = "\
fn run(value: Option<u8>) -> u8 {
    let _ = value.unwrap_or(0);
    let _ = value.unwrap_or_default();
    debug_assert!(value.is_some());
    value.map_or(0, |value| value)
}
";
        assert_sites(source, &[]);
    }

    #[test]
    fn a_panic_in_a_const_item_is_not_found() {
        let source = "\
const LIMIT: u8 = match checked() {
    Some(limit) => limit,
    None => panic!(\"the limit is out of range\"),
};

struct App;

impl App {
    const SIZE: u8 = checked().unwrap();
}
";
        assert_sites(source, &[]);
    }
}
