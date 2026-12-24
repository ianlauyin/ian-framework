use std::path::Path;

use syn::Expr;
use syn::ExprLit;
use syn::Lit;
use syn::LitStr;
use syn::Stmt;

use crate::diagnostic::Diagnostic;
use crate::file::rs::RsFile;
use crate::file::rs::node::Node;
use crate::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "exception-code",
    reason: Some("The error code is a constant."),
};

pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    if !path.starts_with("src") {
        return Vec::new();
    }
    file.nodes
        .iter()
        .filter_map(literal_code)
        .map(|code| {
            let start = code.span().start();
            Diagnostic::ian_lint(
                path,
                start.line as u32,
                start.column as u32 + 1,
                RULE,
                "The error code in `exception!` is a string literal.",
                "Pass a constant for the error code.",
            )
        })
        .collect()
}

/// The string literal of `code = "..."` in an `exception!`.
fn literal_code(node: &Node) -> Option<&'static LitStr> {
    let Node::Macro { mac, args } = node else {
        return None;
    };
    if mac.path.segments.last()?.ident != "exception" {
        return None;
    }
    args.iter().find_map(|arg| {
        if let Stmt::Expr(Expr::Assign(assign), _) = arg
            && let Expr::Path(name) = &*assign.left
            && name.path.is_ident("code")
            && let Expr::Lit(ExprLit { lit: Lit::Str(value), .. }) = &*assign.right
        {
            Some(value)
        } else {
            None
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::lint::shared_rules::rs::tests::with_source;

    #[test]
    fn a_constant_error_code_passes() {
        let source = "\
fn build(err: Error) {
    let _ = exception!(code = CODE, \"message\");
    let _ = exception!(severity = Severity::Warn, code = CODE, \"message\", source = err);
    let _ = exception!(code = error_code(&err), \"message\");
    let _ = exception!(code = CODE, \"message\", source = exception!(code = OTHER, \"inner\"));
}
";
        assert!(with_source(Path::new("src/app.rs"), source, diagnose).is_empty());
    }

    #[test]
    fn a_string_literal_error_code_fails() {
        let source = "\
fn build() {
    let _ = exception!(code = \"CODE\", \"message\");
    let _ = exception!(
        severity = Severity::Warn,
        code = \"CODE\",
        \"message\",
    );
    let _ = exception!(code = CODE, \"message\", source = exception!(code = \"INNER\", \"inner\"));
}
";
        let found = with_source(Path::new("src/app.rs"), source, diagnose);
        assert_eq!(found.len(), 3);
        assert_eq!(found[0].line, 2);
        assert_eq!(found[0].rule.id, "exception-code");
        assert_eq!(found[0].problem, "The error code in `exception!` is a string literal.");
        assert_eq!(found[0].fix.as_deref().unwrap_or_default(), "Pass a constant for the error code.");
        assert_eq!(found[1].line, 5);
        assert_eq!(found[2].line, 8);
        assert!(found.iter().all(|item| item.problem == found[0].problem));
        assert!(found.iter().all(|item| item.fix.as_deref().unwrap_or_default() == found[0].fix.as_deref().unwrap_or_default()));
    }

    #[test]
    fn a_file_that_is_not_in_src_passes() {
        let source = "\
fn build() {
    let _ = exception!(code = \"CODE\", \"message\");
}
";
        assert!(with_source(Path::new("tests/app.rs"), source, diagnose).is_empty());
    }

    #[test]
    fn a_string_literal_error_code_in_another_macro_call_fails() {
        let source = "\
fn build() {
    let _ = vec![exception!(code = \"CODE\", \"message\")];
    exception!(code = \"CODE\", \"message\");
}
";
        let lines: Vec<_> = with_source(Path::new("src/app.rs"), source, diagnose).into_iter().map(|item| item.line).collect();
        assert_eq!(lines, vec![2, 3]);
    }
    #[test]
    fn an_error_code_in_a_nested_macro_call_is_reported_one_time() {
        let source = "\
fn build() {
    let _ = exception!(code = \"OUTER\", format!(\"{}\", exception!(code = \"INNER\", \"inner\")), source = exception!(code = \"SOURCE\", \"source\"));
}
";
        assert_eq!(with_source(Path::new("src/app.rs"), source, diagnose).len(), 3);
    }
}
