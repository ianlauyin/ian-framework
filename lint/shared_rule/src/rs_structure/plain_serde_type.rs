use std::collections::BTreeSet;
use std::path::Path;

use syn::Attribute;
use syn::Field;
use syn::Fields;
use syn::Ident;
use syn::Item;
use syn::spanned::Spanned;

use ian_lint_core::diagnostic::Diagnostic;
use ian_lint_core::file::rs::derive::derives;
use ian_lint_core::file::rs::node::Node;
use ian_lint_core::file::rs::position::SpannedExt as _;
use ian_lint_core::file_tree::FileTree;
use ian_lint_core::lint::rule::Rule;

pub const RULE: Rule = Rule {
    id: "plain-serde-type",
    reason: Some("The definition of a type shows its JSON."),
};

const SERDE_TRAITS: [&str; 2] = ["Serialize", "Deserialize"];

pub fn diagnose(files: &FileTree) -> Vec<Diagnostic> {
    let items: Vec<_> = files
        .files()
        .filter(|(path, _)| path.starts_with("src"))
        .filter_map(|(path, file)| Some((path, file.rs()?)))
        .flat_map(|(path, rs)| rs.modules().flatten().map(move |item| (path, item)))
        .collect();
    let aliases = items.iter().filter_map(|(_, item)| if let Item::Type(alias) = item { Some(&alias.ident) } else { None }).collect();

    let mut diagnostics = Vec::new();
    for (path, item) in items {
        if let Item::Struct(item) = item
            && has_json(&item.attrs)
        {
            if matches!(item.fields, Fields::Named(_)) {
                diagnostics.extend(diagnose_fields(path, item.fields.iter(), &aliases));
            } else {
                let problem = format!("The struct `{}` has serde, but it has no named fields.", item.ident);
                let fix = "Use a struct with named fields, or use the inner type in the field.";
                diagnostics.push(diagnostic(path, &item.ident, problem, fix));
            }
        } else if let Item::Enum(item) = item
            && has_json(&item.attrs)
        {
            let fields = item.variants.iter().flat_map(|variant| &variant.fields);
            diagnostics.extend(diagnose_fields(path, fields, &aliases));
        } else if let Item::Impl(item) = item
            && let Some((trait_path, _)) = &item.trait_
            && let Some(name) = trait_path.segments.last().map(|segment| &segment.ident)
            && SERDE_TRAITS.iter().any(|serde_trait| name == serde_trait)
        {
            let problem = format!("The code has an impl of `{name}`.");
            let fix = format!("Use `#[derive({name})]`.");
            diagnostics.push(diagnostic(path, item, problem, &fix));
        }
    }
    diagnostics
}

fn diagnose_fields(path: &Path, fields: impl Iterator<Item = &'static Field>, aliases: &BTreeSet<&Ident>) -> Vec<Diagnostic> {
    let names = fields.flat_map(|field| Node::names_of_type(&field.ty));
    names
        .filter(|name| aliases.contains(name))
        .map(|name| {
            let problem = format!("The type of the field has the type alias `{name}`.");
            let fix = "Write the type that the alias gives.";
            diagnostic(path, name, problem, fix)
        })
        .collect()
}

fn has_json(attrs: &[Attribute]) -> bool {
    SERDE_TRAITS.iter().any(|serde_trait| derives(attrs, serde_trait))
}

fn diagnostic(path: &Path, node: &impl Spanned, problem: String, fix: &str) -> Diagnostic {
    let (line, column) = node.position();
    Diagnostic::ian_lint(path, line, column, RULE, problem, fix)
}
