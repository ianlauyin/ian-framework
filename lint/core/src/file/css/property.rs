pub struct Property {
    pub name: String,
    pub line: u32,
    pub column: u32,
}

impl Property {
    /// The `var(--name)` at the start of `text`. `position` runs only when there is one, because the parser calls this for each byte.
    pub fn parse(text: &str, position: impl FnOnce() -> (u32, u32)) -> Option<Self> {
        let name = Self::parse_name(text.strip_prefix("var(")?)?.to_owned();
        let (line, column) = position();
        Some(Self { name, line, column })
    }

    /// The custom property at the start of `text`, such as `--name`.
    pub fn parse_name(text: &str) -> Option<&str> {
        let text = text.trim_start();
        let end = text.find(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_')).unwrap_or(text.len());
        text.get(..end).filter(|name| name.starts_with("--"))
    }
}

#[cfg(test)]
mod tests {
    use super::Property;

    #[test]
    fn parse_name_is_the_custom_property_at_the_start() {
        let names = ["--a-b_1: 1px", "  --a)", "--é, 1px", "a--b", "-a", ""].map(Property::parse_name);
        assert_eq!(names, [Some("--a-b_1"), Some("--a"), Some("--é"), None, None, None]);
    }

    #[test]
    fn parse_reads_only_a_var_at_the_start() {
        let used = Property::parse("var( --a, 1px)", || (2, 3)).unwrap();
        assert_eq!((used.name.as_str(), used.line, used.column), ("--a", 2, 3));
        assert!(Property::parse("calc(var(--a))", || (1, 1)).is_none());
        assert!(Property::parse("var(a)", || (1, 1)).is_none());
    }
}
