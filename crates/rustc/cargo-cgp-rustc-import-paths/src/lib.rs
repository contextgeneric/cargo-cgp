#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`. The crate that
// holds them all is `rustc_driver`, which a test of this crate needs to link.
extern crate rustc_driver as _;
extern crate rustc_hir;
extern crate rustc_middle;
extern crate rustc_span;

mod import_path;
mod name_in_module;
mod short_names;

pub use import_path::{
    SearchModules, has_one_import_path, hiding_crate, import_path, public_dependency_path,
};
pub use name_in_module::{
    ReadModuleNames, ReadScopesAround, is_in_scope_as, is_name_taken, name_in_module,
};
pub use short_names::{SearchShortNames, short_names_called};
