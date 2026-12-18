pub mod check;
pub mod cross_file;
pub mod css;
pub mod no_comment;
pub mod rs;
pub mod ts;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Rule {
    pub id: &'static str,
    /// Why the rule exists. A rule of Biome or Stylelint has none.
    pub reason: Option<&'static str>,
}
