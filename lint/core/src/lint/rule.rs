use std::path::Path;

use crate::diagnostic::Diagnostic;
use crate::file::css::CssFile;
use crate::file::rs::RsFile;
use crate::file::ts::TsFile;
use crate::file_tree::FileTree;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Rule {
    pub id: &'static str,
    /// Why the rule exists. A rule of Biome or Stylelint has none.
    pub reason: Option<&'static str>,
}

/// A rule that needs more than one file. It loops over the file tree itself. The root is an absolute path: a rule can
/// use it to read a folder that is not in the tree.
pub type StructureDiagnose = fn(&Path, &FileTree) -> Vec<Diagnostic>;
/// The arguments are the path and the size in bytes of an image.
pub type ImageDiagnose = fn(&Path, u64) -> Vec<Diagnostic>;
pub type CssDiagnose = fn(&Path, &CssFile) -> Vec<Diagnostic>;
pub type RsDiagnose = fn(&Path, &RsFile) -> Vec<Diagnostic>;
pub type TsDiagnose = fn(&Path, &TsFile) -> Vec<Diagnostic>;

/// A set of rules: the shared rules, or the rules that one linter adds to them.
///
/// Each path that a rule gets is relative to the root: the package folder or the crate folder.
#[derive(Default)]
pub struct Rules<'a> {
    /// Runs only on a frontend package.
    pub fe_structure: &'a [StructureDiagnose],
    /// Runs only on a backend crate.
    pub rs_structure: &'a [StructureDiagnose],
    pub image: &'a [ImageDiagnose],
    pub css: &'a [CssDiagnose],
    pub rs: &'a [RsDiagnose],
    pub ts: &'a [TsDiagnose],
}
