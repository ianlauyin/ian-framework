use core::fmt;

#[derive(PartialEq, Eq)]
pub enum Head {
    Id(String),
    Class(String),
    /// `>`, `+` or `~`.
    Combinator,
    Parent(ParentRelation),
    /// `:hover`, `::before`.
    Pseudo,
    /// `div`, `*`, `[attr]`.
    Tag,
}

#[derive(PartialEq, Eq)]
pub enum ParentRelation {
    /// `&`, `&.a`, `&:hover`, `& > a`.
    Ok,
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
            Self::Pseudo => formatter.write_str("a pseudo-class selector"),
            Self::Tag => formatter.write_str("a tag selector"),
        }
    }
}

impl Head {
    pub fn parse(selector: &str) -> (Self, bool) {
        if let Some(rest) = selector.strip_prefix('#') {
            let (name, head_only) = name(rest);
            (Self::Id(name.to_owned()), head_only)
        } else if let Some(rest) = selector.strip_prefix('.') {
            let (name, head_only) = name(rest);
            (Self::Class(name.to_owned()), head_only)
        } else if let Some(rest) = selector.strip_prefix('&') {
            (Self::Parent(parent_relation(rest)), rest.is_empty())
        } else if selector.starts_with(['>', '+', '~']) {
            (Self::Combinator, false)
        } else if selector.starts_with(':') {
            (Self::Pseudo, false)
        } else {
            (Self::Tag, false)
        }
    }
}

fn name(rest: &str) -> (&str, bool) {
    let end = rest.find(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_')).unwrap_or(rest.len());
    (rest.get(..end).unwrap_or_default(), end == rest.len())
}

fn parent_relation(rest: &str) -> ParentRelation {
    if rest.chars().filter(|c| !c.is_whitespace()).eq(":where(&)".chars()) {
        return ParentRelation::Same;
    }
    let descendant = rest.trim_start();
    if descendant.len() == rest.len() || descendant.starts_with(['>', '+', '~']) {
        ParentRelation::Ok
    } else if descendant.starts_with(['.', '#']) {
        ParentRelation::DescendantName
    } else {
        ParentRelation::DescendantTag
    }
}
