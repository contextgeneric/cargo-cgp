#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod code;
mod module_type;
mod not_open;
mod not_open_decision;
mod not_open_stage;
mod signals;
mod type_text;

pub use code::MODULE_TYPE_NOT_OPEN;
pub use module_type::{
    CanListModuleTypes, CanReadModuleAlias, ModuleAlias, ModuleAliasReader,
    ModuleAliasReaderComponent, ModuleType, ModuleTypeLister, ModuleTypeListerComponent,
};
pub use not_open::{
    ModuleTypeNotOpen, PlanModuleTypeNotOpen, UnopenedType, module_type_not_open_help,
    plan_module_type_not_open,
};
pub use not_open_decision::ClassifyModuleTypeNotOpen;
pub use not_open_stage::ModuleTypeNotOpenStage;
pub use signals::compared_types_in_text;
pub use type_text::{Mention, ReadType, read_type};
