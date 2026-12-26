#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod alias_use;
mod code;
mod definition_context;
mod module_type;
mod not_open;
mod not_open_decision;
mod not_open_stage;
mod signals;
mod type_text;
mod without_context;
mod without_context_decision;
mod without_context_stage;

pub use alias_use::{
    AliasUse, AliasUseFinder, AliasUseFinderComponent, CanFindAliasUse, HasAliasUseType,
};
pub use code::{MODULE_TYPE_NOT_OPEN, MODULE_TYPE_WITHOUT_CONTEXT};
pub use definition_context::{
    CanReadDefinitionContext, DefinitionContextReader, DefinitionContextReaderComponent,
    DefinitionContexts,
};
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
pub use signals::{compared_types_in_text, is_context_of_alias_text};
pub use type_text::{Mention, ReadType, read_type};
pub use without_context::{
    ModuleTypeWithoutContext, PlanModuleTypeWithoutContext, module_type_without_context_help,
    module_type_without_context_note, plan_module_type_without_context,
};
pub use without_context_decision::ClassifyModuleTypeWithoutContext;
pub use without_context_stage::ModuleTypeWithoutContextStage;
