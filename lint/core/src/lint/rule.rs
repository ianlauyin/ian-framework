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

/// A rule that needs more than one file. It loops over the file tree itself. The path is the
/// absolute path of the folder of the side.
pub type StructureDiagnose = fn(&Path, &FileTree) -> Vec<Diagnostic>;
/// A rule that checks the two sides of a project against each other.
///
/// The arguments are the absolute path of the root, the files of the frontend, and the files of the backend.
/// The path of a diagnostic is relative to the frontend folder.
pub type ProjectStructureDiagnose = fn(&Path, &FileTree, &FileTree) -> Vec<Diagnostic>;
/// The arguments are the path and the size in bytes of an image.
pub type ImageDiagnose = fn(&Path, u64) -> Vec<Diagnostic>;
pub type CssDiagnose = fn(&Path, &CssFile) -> Vec<Diagnostic>;
pub type RsDiagnose = fn(&Path, &RsFile) -> Vec<Diagnostic>;
pub type TsDiagnose = fn(&Path, &TsFile) -> Vec<Diagnostic>;

/// A set of rules: the shared rules, or the rules that one linter adds to them.
///
/// Each path that a rule gets is relative to the folder of the side: the package folder or the crate folder.
#[derive(Default)]
pub struct Rules<'a> {
    /// Runs only on a root with a frontend package and a backend crate.
    pub project_structure: &'a [ProjectStructureDiagnose],
    /// Runs only on a frontend package.
    pub fe_structure: &'a [StructureDiagnose],
    /// Runs only on a backend crate.
    pub rs_structure: &'a [StructureDiagnose],
    pub image: &'a [ImageDiagnose],
    pub css: &'a [CssDiagnose],
    pub rs: &'a [RsDiagnose],
    pub ts: &'a [TsDiagnose],
}
