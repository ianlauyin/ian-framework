use core::fmt;

#[derive(PartialEq, Eq)]
pub enum Head {
    Id(String),
    Class(String),
    /// `>`, `+` or `~`.
    Combinator,
    /// `None` for `&`.
    Parent(Option<AfterParent>),
    /// `:is(.a, .b)`, `:where(.a)`.
    SelectorList,
    /// `:hover`, `::before`.
    Pseudo,
    /// `div`, `*`, `[attr]`.
    Tag,
}

#[derive(PartialEq, Eq)]
pub enum AfterParent {
    /// `&.a`, `&:hover`, `&-suffix`.
    Compound,
    /// `& > a`, `&+a`.
    Combinator,
    /// `&:where(&)`.
    Same,
    /// `& .a`, `& #a`.
    DescendantName,
    /// `& div`.
    DescendantTag,
}

impl fmt::Display for Head {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Id(name) => write!(formatter, "`#{name}`"),
            Self::Class(name) => write!(formatter, "`.{name}`"),
            Self::Combinator => formatter.write_str("a combinator selector"),
            Self::Parent(_) => formatter.write_str("an `&` selector"),
            Self::SelectorList => formatter.write_str("an `:is()` or `:where()` selector"),
            Self::Pseudo => formatter.write_str("a pseudo-class selector"),
            Self::Tag => formatter.write_str("a tag selector"),
        }
    }
}

impl Head {
    pub fn parse(selector: &str) -> Self {
        if let Some(rest) = selector.strip_prefix('#') {
            Self::Id(name(rest).to_owned())
        } else if let Some(rest) = selector.strip_prefix('.') {
            Self::Class(name(rest).to_owned())
        } else if let Some(rest) = selector.strip_prefix('&') {
            Self::Parent(after_parent(rest))
        } else if selector.starts_with(['>', '+', '~']) {
            Self::Combinator
        } else if selector.starts_with(":is(") || selector.starts_with(":where(") {
            Self::SelectorList
        } else if selector.starts_with(':') {
            Self::Pseudo
        } else {
            Self::Tag
        }
    }
}

fn name(rest: &str) -> &str {
    let end = rest.find(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_')).unwrap_or(rest.len());
    rest.get(..end).unwrap_or_default()
}

fn after_parent(rest: &str) -> Option<AfterParent> {
    if rest.chars().filter(|c| !c.is_whitespace()).eq(":where(&)".chars()) {
        return Some(AfterParent::Same);
    }
    let descendant = rest.trim_start();
    if descendant.is_empty() {
        None
    } else if descendant.starts_with(['>', '+', '~']) {
        Some(AfterParent::Combinator)
    } else if descendant.len() == rest.len() {
        Some(AfterParent::Compound)
    } else if descendant.starts_with(['.', '#']) {
        Some(AfterParent::DescendantName)
    } else {
        Some(AfterParent::DescendantTag)
    }
}

#[cfg(test)]
mod tests {
    use super::AfterParent;
    use super::Head;

    #[test]
    fn head_is_the_first_simple_selector() {
        let cases = [
            ("#a-b > .c", Head::Id("a-b".to_owned())),
            (".a_b:hover", Head::Class("a_b".to_owned())),
            ("> .a", Head::Combinator),
            ("+ .a", Head::Combinator),
            ("~ .a", Head::Combinator),
            (":is(.a, .b)", Head::SelectorList),
            (":where(.a) .b", Head::SelectorList),
            (":hover", Head::Pseudo),
            ("::before", Head::Pseudo),
            ("div", Head::Tag),
            ("*", Head::Tag),
            ("[type]", Head::Tag),
        ];
        for (selector, head) in cases {
            assert!(Head::parse(selector) == head, "{selector}");
        }
    }

    #[test]
    fn parent_head_tells_what_comes_after_the_parent() {
        let cases = [
            ("&", None),
            ("&.a", Some(AfterParent::Compound)),
            ("&:hover", Some(AfterParent::Compound)),
            ("&-suffix", Some(AfterParent::Compound)),
            ("& > a", Some(AfterParent::Combinator)),
            ("&+a", Some(AfterParent::Combinator)),
            ("&:where(&)", Some(AfterParent::Same)),
            ("& .a", Some(AfterParent::DescendantName)),
            ("& #a", Some(AfterParent::DescendantName)),
            ("& div", Some(AfterParent::DescendantTag)),
        ];
        for (selector, after_parent) in cases {
            assert!(Head::parse(selector) == Head::Parent(after_parent), "{selector}");
        }
    }

    #[test]
    fn head_is_shown_as_text_for_a_report() {
        let shown = ["#a", ".a", "> .a", "&.a", ":hover", "div"].map(|selector| Head::parse(selector).to_string());
        assert_eq!(shown, ["`#a`", "`.a`", "a combinator selector", "an `&` selector", "a pseudo-class selector", "a tag selector"]);
    }
}
