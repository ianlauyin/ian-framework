// `Exception::__new` builds an `Exception` outside `exception.rs`.
// Build the `Exception` with `exception!`.
// Why a lint rule: The `exception!` macro builds an `Exception`.

use syn::spanned::Spanned as _;
use syn::visit::Visit;
use syn::{Macro, Path as SynPath, visit};

use crate::diagnostic::Diagnostic;
use crate::file::place::Place;
use crate::file::rs::macro_body::stmts;
use crate::file::rs::source::RsFile;
use crate::rule::Rule;
use crate::rule::report::RuleReport;
use crate::rule::rs::RsRule;

pub const RULE: Rule = Rule {
    id: "exception-new",
    reason: "The `exception!` macro builds an `Exception`.",
};

pub(crate) const RS_RULE: RsRule = RsRule::file(check);
pub(crate) const FRAMEWORK_RS_RULE: RsRule = RsRule::file(check_framework);

pub fn check(file: &RsFile) -> Vec<Diagnostic> {
    check_file(file, false)
}

pub fn check_framework(file: &RsFile) -> Vec<Diagnostic> {
    check_file(file, true)
}

fn check_file(file: &RsFile, allow_exception_rs: bool) -> Vec<Diagnostic> {
    if allow_exception_rs && Place::new(file.path, file.srcs).is_file("exception.rs") {
        return Vec::new();
    }
    let Some(ast) = file.ast else {
        return Vec::new();
    };
    let mut report = RuleReport::new(file.path, file.source, RULE);
    let mut pass = Pass {
        report: &mut report,
    };
    pass.visit_file(ast);
    report.finish()
}

struct Pass<'a, 'b> {
    report: &'b mut RuleReport<'a>,
}

impl Visit<'_> for Pass<'_, '_> {
    fn visit_path(&mut self, path: &SynPath) {
        let mut previous = String::new();
        for segment in &path.segments {
            let name = segment.ident.to_string();
            if previous == "Exception" && name == "__new" {
                self.report.at_span(
                    path.span(),
                    "`Exception::__new` builds an `Exception` outside `exception.rs`.",
                    "Build the `Exception` with `exception!`.",
                );
                break;
            }
            previous = name;
        }
        visit::visit_path(self, path);
    }

    fn visit_macro(&mut self, mac: &Macro) {
        visit::visit_macro(self, mac);
        for stmt in &stmts(mac) {
            self.visit_stmt(stmt);
        }
    }
}
