pub mod check;
pub mod project;
pub mod shared;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Rule {
    pub id: &'static str,
    /// Why the rule exists. A rule of Biome or Stylelint has none.
    pub reason: Option<&'static str>,
}
