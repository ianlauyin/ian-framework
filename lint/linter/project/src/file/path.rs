use std::ffi::OsStr;
use std::path::Path;
use std::path::PathBuf;

use ian_lint_core::file::case::Case;
use ian_lint_core::file::path::PathExt as _;

pub(crate) trait PathExt {
    /// The first part below `src`: `util` for `src/util/money.ts`. `None` for a path outside `src`.
    fn folder_in_src(&self) -> Option<&str>;

    /// A file that a rule reads: a TypeScript file that is not a `.d.ts` file, a CSS file, or a Rust file.
    fn is_source(&self) -> bool;
}

impl PathExt for Path {
    fn folder_in_src(&self) -> Option<&str> {
        self.strip_prefix("src").ok()?.iter().next()?.to_str()
    }

    fn is_source(&self) -> bool {
        let name = self.name().unwrap_or_default();
        let is_typescript = name.ends_with(".ts") || name.ends_with(".tsx");
        name.ends_with(".rs") || name.ends_with(".css") || (is_typescript && !name.ends_with(".d.ts"))
    }
}

/// The paths of the frontend package.
pub(crate) trait FePathExt {
    /// The path of a file that this file imports, such as `src/util/money` for `util/money`, or for `./money` in a file of
    /// `src/util`. `None` for a relative path that goes out of the src folder, and for a relative path in a file outside it.
    fn import_target(&self, import_path: &str) -> Option<PathBuf>;

    /// The name of the module, when the path is `src/module/{module}/index.ts`.
    fn module_of_index(&self) -> Option<&str>;

    /// The folder of the page that has the file: `src/page/order` for `src/page/order/Main/Form/index.tsx` and
    /// `src/page/order/util/format.ts`, and `src/page`, the root page, for `src/page/Main/index.tsx`. A page folder
    /// starts with a lowercase letter and is not `util`; a component folder, such as `Main`, does not. `None` for a
    /// path outside `src/page`.
    ///
    /// The last part is read as a file name, so the page of the folder `src/page/order` itself is `src/page`.
    fn page(&self) -> Option<&Path>;

    /// `team/client_view.rs` for the ajax file `team/client-view.ts`, and also for a file with a wrong case, such as
    /// `team/clientView.ts`.
    fn rust_path(&self) -> PathBuf;
}

impl FePathExt for Path {
    fn import_target(&self, import_path: &str) -> Option<PathBuf> {
        if !import_path.starts_with('.') {
            return Some(Path::new("src").join(import_path));
        }
        let mut target = self.parent()?.to_path_buf();
        for part in import_path.split('/') {
            match part {
                "." | "" => {}
                ".." => {
                    target.pop();
                }
                _ => target.push(part),
            }
            if !target.starts_with("src") {
                return None;
            }
        }
        Some(target)
    }

    fn module_of_index(&self) -> Option<&str> {
        if !self.ends_with("index.ts") {
            return None;
        }
        let folder = self.parent()?;
        if folder.parent() != Some(Path::new("src/module")) {
            return None;
        }
        folder.name()
    }

    fn page(&self) -> Option<&Path> {
        let folder = self.parent()?;
        if !folder.starts_with("src/page") {
            return None;
        }
        let is_page = |name: &OsStr| name.to_str().is_some_and(|name| name != "util" && name.starts_with(|first: char| first.is_ascii_lowercase()));
        folder.ancestors().find(|ancestor| ancestor.iter().skip(2).all(is_page))
    }

    fn rust_path(&self) -> PathBuf {
        let path = self.with_extension("");
        let names = path.iter().map(|name| Case::Snake.convert(&name.to_string_lossy()));
        names.collect::<PathBuf>().with_extension("rs")
    }
}

/// The paths of the backend crate.
pub(crate) trait BePathExt {
    /// A `router.rs` file, or a file in a `router` folder at any depth.
    fn is_router(&self) -> bool;
}

impl BePathExt for Path {
    fn is_router(&self) -> bool {
        self.ends_with("router.rs") || self.parent().is_some_and(|folder| folder.iter().any(|part| part == "router"))
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::BePathExt as _;
    use super::FePathExt as _;
    use super::PathExt as _;

    #[test]
    fn folder_in_src_is_the_first_part_below_src() {
        assert_eq!(Path::new("src/util/money.ts").folder_in_src(), Some("util"));
        assert_eq!(Path::new("src/util").folder_in_src(), Some("util"));
        assert_eq!(Path::new("src").folder_in_src(), None);
        assert_eq!(Path::new("tests/src/util/money.ts").folder_in_src(), None);
    }

    #[test]
    fn is_source_is_a_file_that_a_rule_reads() {
        let names = ["a.ts", "a.tsx", "a.css", "a.rs", "a.d.ts", "a.md", "a.png"];
        assert_eq!(names.map(|name| Path::new(name).is_source()), [true, true, true, true, false, false, false]);
    }

    #[test]
    fn import_target_is_the_path_from_the_folder_of_the_side() {
        let path = Path::new("src/util/money.ts");
        assert_eq!(path.import_target("util/format").as_deref(), Some(Path::new("src/util/format")));
        assert_eq!(path.import_target("./format").as_deref(), Some(Path::new("src/util/format")));
        assert_eq!(path.import_target("../module/cart").as_deref(), Some(Path::new("src/module/cart")));
        assert_eq!(path.import_target("../../script/a"), None);
        assert_eq!(Path::new("script/a.ts").import_target("./b"), None);
    }

    #[test]
    fn module_of_index_is_only_of_the_index_of_a_module() {
        assert_eq!(Path::new("src/module/cart/index.ts").module_of_index(), Some("cart"));
        assert_eq!(Path::new("src/module/cart/types.ts").module_of_index(), None);
        assert_eq!(Path::new("src/module/index.ts").module_of_index(), None);
        assert_eq!(Path::new("src/module/cart/item/index.ts").module_of_index(), None);
    }

    #[test]
    fn page_is_the_folder_above_the_components() {
        let page = |path: &'static str| Path::new(path).page();
        assert_eq!(page("src/page/order/Main/Form/index.tsx"), Some(Path::new("src/page/order")));
        assert_eq!(page("src/page/order/util/format.ts"), Some(Path::new("src/page/order")));
        assert_eq!(page("src/page/order/detail/context.ts"), Some(Path::new("src/page/order/detail")));
        assert_eq!(page("src/page/Main/list/index.tsx"), Some(Path::new("src/page")));
        assert_eq!(page("src/page/index.tsx"), Some(Path::new("src/page")));
        assert_eq!(page("src/page/order"), Some(Path::new("src/page")));
        assert_eq!(page("src/util/money.ts"), None);
    }

    #[test]
    fn rust_path_is_snake_case_for_each_case_of_the_ajax_file() {
        for path in ["team/client-view.ts", "team/clientView.ts", "team/client_view.ts"] {
            assert_eq!(Path::new(path).rust_path(), Path::new("team/client_view.rs"), "{path}");
        }
    }

    #[test]
    fn is_router_is_a_router_file_or_a_file_in_a_router_folder() {
        let is_router = [
            "src/router.rs",
            "src/ops/router.rs",
            "src/router/api/client.rs",
            "src/router/mod.rs",
            "src/routers.rs",
            "src/view/client.rs",
        ];
        assert_eq!(is_router.map(|path| Path::new(path).is_router()), [true, true, true, true, false, false]);
    }
}
