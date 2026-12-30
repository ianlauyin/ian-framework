#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::tests_outside_test_module,
    reason = "An integration test file is a test module."
)]

mod ajax_folder;
mod ajax_import;
mod component_props;
mod file_name;
mod framework_import;
mod import_boundary;
mod jsx_prop_read;
mod module_definition;
mod module_registration;
mod no_comment;
mod no_direct_browser_io;
mod page_action_read;
mod page_context;
mod page_main_folder;
mod relative_import;
mod solid_import;
pub(crate) mod support;
mod top_level_name_case;
mod unrelated_page_import;
