#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod code;
mod entry_generics;

pub use code::{ENTRY_PARAMETERS_NOT_IN_KEY, GENERIC_DEFAULT_IMPL, LOOP_KEY_WITHOUT_VARIABLE};
pub use entry_generics::{
    EntryMistake, EntryParametersNotInKey, EntryTable, GenericDefaultImpl, LoopKeyWithoutVariable,
    ParameterUse, PlanEntryParametersNotInKey, PlanGenericDefaultImpl, PlanLoopKeyWithoutVariable,
    entry_parameters_not_in_key_help, generic_default_impl_help, loop_key_without_variable_help,
    plan_entry_parameters_not_in_key, plan_generic_default_impl, plan_loop_key_without_variable,
};
