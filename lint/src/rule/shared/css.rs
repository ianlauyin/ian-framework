pub mod global_prefix;
pub mod nested_selector;
pub mod no_comment;
pub mod page_css;
pub mod single_root_selector;

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::css::CssFile;

/// A rule gets each `.css` file of the frontend, with the src folders of the frontend.
pub type Diagnose = fn(&Path, &CssFile, &[PathBuf]) -> Vec<Diagnostic>;

/// The two rulesets run the same rules. `no_comment` is not in the list: an ignore comment cannot stop it, so
/// `rule::check` runs it.
pub const RULES: [Diagnose; 4] = [single_root_selector::diagnose, global_prefix::diagnose, nested_selector::diagnose, page_css::diagnose];

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::config::Ruleset;
    use crate::file::File;
    use crate::rule::Rule;
    use crate::rule::check::check_file;

    pub(crate) const FOOTER: &str = "src/module/main/Footer/index.css";
    pub(crate) const BUTTON: &str = "src/component/Button/index.css";

    pub(crate) fn check(path: &str, rule: &Rule, css: &str) -> Vec<String> {
        let path = Path::new(path);
        let srcs = [PathBuf::from("src")];
        let file = File::Css {
            source: css.to_owned(),
            css: CssFile::parse(css).unwrap(),
        };
        check_file(path, &file, &srcs, Ruleset::Project)
            .into_iter()
            .filter(|diagnostic| diagnostic.rule == *rule)
            .map(|diagnostic| format!("{}:{} {} | {}", diagnostic.path.display(), diagnostic.line, diagnostic.problem, diagnostic.fix.unwrap_or_default()))
            .collect()
    }
}
