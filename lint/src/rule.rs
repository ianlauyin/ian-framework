pub mod check;
pub mod css;
pub mod folder;
pub(crate) mod report;
pub mod rs;
pub mod ts;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Rule {
    pub id: &'static str,
    /// Why the rule exists.
    pub reason: &'static str,
}
