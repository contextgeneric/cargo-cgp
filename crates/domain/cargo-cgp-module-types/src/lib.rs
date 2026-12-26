#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod module_type;

pub use module_type::{
    CanListModuleTypes, CanReadModuleAlias, ModuleAlias, ModuleAliasReader,
    ModuleAliasReaderComponent, ModuleType, ModuleTypeLister, ModuleTypeListerComponent,
};
