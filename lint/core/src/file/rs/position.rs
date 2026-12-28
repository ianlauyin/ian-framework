use syn::spanned::Spanned;

pub trait SpannedExt {
    /// The line and the column of the start of the node. Both start at 1.
    ///
    /// For a node with many tokens, it reads each token, so call it only when a diagnostic needs it.
    fn position(&self) -> (u32, u32);
}

impl<T: Spanned + ?Sized> SpannedExt for T {
    fn position(&self) -> (u32, u32) {
        let start = self.span().start();
        (start.line as u32, start.column as u32 + 1)
    }
}

#[cfg(test)]
mod tests {
    use syn::ItemFn;

    use super::SpannedExt as _;

    #[test]
    fn position_is_the_line_and_the_column_from_one() {
        let function: ItemFn = syn::parse_str("fn a() {\n    b\n}").unwrap();
        assert_eq!(function.position(), (1, 1));
        assert_eq!(function.sig.ident.position(), (1, 4));
        assert_eq!(function.block.stmts[0].position(), (2, 5));
    }
}
