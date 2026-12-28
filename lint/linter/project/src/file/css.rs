use ian_lint_core::file::css::CssFile;
use ian_lint_core::file::css::selector::Selector;

pub(crate) trait CssFileExt {
    /// The first selector. In the `index.css` of a component, it selects the root tag.
    fn root(&self) -> Option<&Selector>;
}

impl CssFileExt for CssFile {
    fn root(&self) -> Option<&Selector> {
        self.selectors.first()
    }
}

#[cfg(test)]
mod tests {
    use ian_lint_core::file::css::CssFile;

    use super::CssFileExt as _;

    #[test]
    fn root_is_the_first_selector() {
        let root = |source: &str| CssFile::parse(source).unwrap().root().map(|root| root.head.to_string());
        assert_eq!(root("@media print { .a { .b {} } }\n.c {}").as_deref(), Some("`.a`"));
        assert_eq!(root("@font-face {}"), None);
    }
}
