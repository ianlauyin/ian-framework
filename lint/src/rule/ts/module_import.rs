// `{specifier}` imports a module outside `index.tsx` and `module/index.ts`.
// Use the module through `this.modules` in a page context or a module. Only `index.tsx` in the src folder and `index.ts` in the module folder import a module.
// Why a lint rule: Only a page reaches a module, so a component cannot call a module directly.

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::ts::declaration::module_paths;
use crate::file::ts::source::TsFile;
use crate::rule::Rule;
use crate::rule::report::RuleReport;
use crate::rule::ts::TsRule;

pub const RULE: Rule = Rule {
    id: "module-import",
    reason: "Only a page reaches a module, so a component cannot call a module directly.",
};

const FOLDER: &str = "module";
const ENTRY: &str = "index.tsx";
const MODULE_ENTRY: &str = "module/index.ts";

pub(crate) const TS_RULE: TsRule = TsRule::source(check);

pub fn check(file: &TsFile) -> Vec<Diagnostic> {
    let place = Place::new(file.path, file.srcs);
    if place.is_file(ENTRY) || place.is_file(MODULE_ENTRY) {
        return Vec::new();
    }
    let parts = place.parts();
    let Some((_, folders)) = parts.split_last() else {
        return Vec::new();
    };
    let own = match folders {
        [FOLDER, name, ..] => Some(*name),
        _ => None,
    };
    let mut report = RuleReport::new(file.path, file.source, RULE);
    for (text, offset) in module_paths(file, false) {
        let target = if is_relative(text) {
            let Some(target) = resolve(folders, text) else {
                continue;
            };
            target
        } else {
            text.split('/').collect()
        };
        let [FOLDER, rest @ ..] = &*target else {
            continue;
        };
        if own.is_some() && rest.first().copied() == own {
            continue;
        }
        report.at_offset(
            offset,
            format!("`{text}` imports a module outside `{ENTRY}` and `{MODULE_ENTRY}`."),
            format!("Use the module through `this.modules` in a page context or a module. Only `{ENTRY}` in the src folder and `{MODULE_ENTRY}` import a module."),
        );
    }
    report.finish()
}

fn is_relative(specifier: &str) -> bool {
    specifier == "."
        || specifier == ".."
        || specifier.starts_with("./")
        || specifier.starts_with("../")
}

fn resolve<'a>(folders: &[&'a str], specifier: &'a str) -> Option<Vec<&'a str>> {
    let mut target = folders.to_vec();
    for part in specifier.split('/') {
        match part {
            "." | "" => {}
            ".." => {
                target.pop()?;
            }
            _ => target.push(part),
        }
    }
    Some(target)
}
