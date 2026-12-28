use std::path::Path;

use syn::Meta;
use syn::Token;
use syn::punctuated::Punctuated;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::RsFile;
use ian_lint_core::file::rs::node::Node;
use ian_lint_core::file::rs::position::SpannedExt as _;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "no-serde-flatten-skip",
    reason: Some("The fields of a type are the same as the keys of its JSON."),
};

pub fn diagnose(path: &Path, file: &RsFile) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for node in &file.nodes {
        let Node::Attribute(attr, _) = node else { continue };
        if !attr.path().is_ident("serde") {
            continue;
        }
        let Ok(parts) = attr.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated) else {
            continue;
        };
        for part in &parts {
            let Some(name) = part.path().get_ident().map(ToString::to_string) else { continue };
            let fix = match name.as_str() {
                "flatten" => "Remove `flatten`. Write the fields in the struct, or keep the type as a nested object.",
                "skip" | "skip_serializing" | "skip_deserializing" | "skip_serializing_if" => "Remove the attribute. Use a different type for the JSON that has only its fields.",
                _ => continue,
            };
            let (line, column) = part.position();
            let problem = format!("The code has the serde attribute `{name}`.");
            diagnostics.push(Diagnostic::ian_lint(path, line, column, RULE, problem, fix));
        }
    }
    diagnostics
}
