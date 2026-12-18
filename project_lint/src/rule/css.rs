pub mod nested_selector_form;
pub mod no_comment;
pub mod page_css_root_id;
pub mod shared_component_class_prefix;
pub mod single_root_selector;

use std::path::{Path, PathBuf};

use crate::diagnostic::Diagnostic;
use crate::file::css::CssFile;

/// A rule gets each `.css` file of the frontend, with the src folders of the frontend.
pub type FileRule = fn(&Path, &CssFile, &[PathBuf]) -> Vec<Diagnostic>;

/// The two rulesets run the same rules. `no_comment` is not in the list: an ignore comment cannot stop it, so
/// `rule::check` runs it.
pub const RULES: [FileRule; 4] = [
    single_root_selector::diagnose,
    shared_component_class_prefix::diagnose,
    nested_selector_form::diagnose,
    page_css_root_id::diagnose,
];

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::config::Ruleset;
    use crate::file::ParsedSourceFile;
    use crate::rule::Rule;
    use crate::rule::check::check_file;

    pub(crate) const FOOTER: &str = "src/module/main/Footer/index.css";
    pub(crate) const BUTTON: &str = "src/component/Button/index.css";

    pub(crate) fn check(path: &str, rule: &Rule, css: &str) -> Vec<String> {
        let path = Path::new(path);
        let srcs = [PathBuf::from("src")];
        let file = ParsedSourceFile::Css {
            source: css.to_owned(),
            css: CssFile::parse(css).unwrap(),
        };
        check_file(path, &file, &srcs, Ruleset::Application)
            .into_iter()
            .filter(|diagnostic| diagnostic.rule == *rule)
            .map(|diagnostic| format!("{}:{} {} | {}", diagnostic.path.display(), diagnostic.line, diagnostic.problem, diagnostic.fix.unwrap_or_default()))
            .collect()
    }
}
