use syn::Expr;
use syn::Stmt;

use crate::file::rs::node::Node;

/// The arguments of an `exception!` call.
#[derive(Default)]
pub struct ExceptionCall {
    /// The value of `code = ...`.
    pub code: Option<&'static Expr>,
    /// The argument that is not an assignment, such as `code = ...`, `severity = ...` or `source = ...`.
    pub message: Option<&'static Expr>,
}

impl ExceptionCall {
    pub fn of_node(node: &Node) -> Option<Self> {
        let Node::Macro { mac, args } = node else {
            return None;
        };
        if mac.path.segments.last()?.ident != "exception" {
            return None;
        }
        let mut call = Self::default();
        for arg in *args {
            let Stmt::Expr(expr, _) = arg else { continue };
            if let Expr::Assign(assign) = expr {
                if matches!(&*assign.left, Expr::Path(name) if name.path.is_ident("code")) {
                    call.code = Some(&assign.right);
                }
            } else if call.message.is_none() {
                call.message = Some(expr);
            }
        }
        Some(call)
    }
}

#[cfg(test)]
mod tests {
    use super::ExceptionCall;

    use crate::file::rs::RsFile;

    /// If each `exception!` call in the body of a function has a code and a message.
    fn calls(body: &str) -> Vec<(bool, bool)> {
        let file = RsFile::parse(&format!("fn run() {{ {body} }}")).unwrap();
        file.nodes.iter().filter_map(ExceptionCall::of_node).map(|call| (call.code.is_some(), call.message.is_some())).collect()
    }

    #[test]
    fn of_node_reads_the_code_and_the_message() {
        assert_eq!(calls("exception!(severity = WARN, code = CODE, \"text\", source = err);"), [(true, true)]);
        assert_eq!(calls("framework::exception!(\"text\");"), [(false, true)]);
        assert_eq!(calls("exception!(code = CODE);"), [(true, false)]);
    }

    #[test]
    fn of_node_skips_a_different_macro() {
        assert!(calls("format!(\"text\");").is_empty());
    }
}
