// `{specifier}` imports a sibling page.
// Move the shared code to a parent page folder, to `component/`, or to `util/`.
// Why a lint rule: A page stays apart from its sibling pages, so a change in one page does not break a different page.

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::ts::declaration::module_paths;
use crate::file::ts::source::TsFile;
use crate::rule::Rule;
use crate::rule::report::RuleReport;
use crate::rule::ts::TsRule;

pub const RULE: Rule = Rule {
    id: "page-import",
    reason: "A page stays apart from its sibling pages, so a change in one page does not break a different page.",
};

const FOLDER: &str = "page";

pub(crate) const TS_RULE: TsRule = TsRule::source(check);

pub fn check(file: &TsFile) -> Vec<Diagnostic> {
    let place = Place::new(file.path, file.srcs);
    let parts = place.parts();
    let Some((_, folders)) = parts.split_last() else {
        return Vec::new();
    };
    let [FOLDER, rest @ ..] = folders else {
        return Vec::new();
    };
    let page = pages(rest);
    if page.is_empty() {
        return Vec::new();
    }
    let Some(page_folder) = file
        .path
        .parent()
        .and_then(|dir| dir.ancestors().nth(rest.len()))
    else {
        return Vec::new();
    };
    let mut report = RuleReport::new(file.path, file.source, RULE);
    for (text, offset) in module_paths(file, true) {
        let target = if is_relative(text) {
            let Some(target) = resolve(folders, text) else {
                continue;
            };
            target
        } else {
            text.split('/').collect()
        };
        let [FOLDER, target @ ..] = &*target else {
            continue;
        };
        let Some(at) = page
            .iter()
            .zip(pages(target))
            .position(|(own, other)| own != other)
        else {
            continue;
        };
        if at + 1 == target.len() && !file.root.join(page_folder).join(target.join("/")).is_dir() {
            continue;
        }
        report.at_offset(
            offset,
            format!("`{text}` imports a sibling page."),
            "Move the shared code to a parent page folder, to `component/`, or to `util/`.",
        );
    }
    report.finish()
}

fn pages<'a>(parts: &'a [&'a str]) -> &'a [&'a str] {
    let count = parts
        .iter()
        .take_while(|name| name.starts_with(|first: char| first.is_ascii_lowercase()))
        .count();
    &parts[..count]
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
