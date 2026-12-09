// The file has no exported function with a name that starts with `{name}` and ends with `Ajax`.
// The function `{found}` does not have a name that starts with `{name}` and ends with `Ajax`.
// Name the function from the path of the file and the name of the handler, and end the name with `Ajax`.
// Why a lint rule: The name of a call gives its handler file and its handler.

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::ts::kind::Kind;
use crate::file::ts::source::TsFile;
use crate::rule::Rule;
use crate::rule::report::RuleReport;
use crate::rule::ts::TsRule;

pub const RULE: Rule = Rule {
    id: "ajax-name",
    reason: "The name of a call gives its handler file and its handler.",
};

const SUFFIX: &str = "Ajax";
const FIX: &str = "Name the function from the path of the file and the name of the handler, and end the name with `Ajax`.";

pub(crate) const TS_RULE: TsRule = TsRule::source(check);

pub fn check(file: &TsFile) -> Vec<Diagnostic> {
    let place = Place::new(file.path, file.srcs);
    let parts = place.parts();
    let ["util", "ajax", "api", rest @ ..] = &*parts else {
        return Vec::new();
    };
    if rest.is_empty() {
        return Vec::new();
    }
    let prefix = lower_first(&pascal_case(rest));
    let mut report = RuleReport::new(file.path, file.source, RULE);
    let mut has_function = false;
    for (function, statement, exported) in file.declarations() {
        let Kind::Function(function) = &file.kind(function) else {
            continue;
        };
        let Some(name) = function.name.filter(|_| exported && !function.is_arrow) else {
            continue;
        };
        has_function = true;
        let name = name.text;
        let handler = name
            .strip_prefix(prefix.as_str())
            .and_then(|rest| rest.strip_suffix(SUFFIX));
        if !handler.is_some_and(|handler| !handler.starts_with(char::is_lowercase)) {
            report.at_offset(
                statement.span.start,
                format!("The function `{name}` does not have a name that starts with `{prefix}` and ends with `{SUFFIX}`."),
                FIX,
            );
        }
    }
    if !has_function {
        report.at_offset(0, format!("The file has no exported function with a name that starts with `{prefix}` and ends with `{SUFFIX}`."), FIX);
    }
    report.finish()
}

fn pascal_case(parts: &[&str]) -> String {
    let mut out = String::new();
    for part in parts {
        let part = part.split('.').next().unwrap_or(part);
        for word in part.split(['-', '_']) {
            let mut chars = word.chars();
            let Some(first) = chars.next() else {
                continue;
            };
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

fn lower_first(name: &str) -> String {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    first.to_lowercase().chain(chars).collect()
}
