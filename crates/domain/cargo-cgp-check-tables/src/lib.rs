#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod check_tables;
mod code;

pub use check_tables::{
    CheckAtUnitParameters, CheckForm, CheckMistake, CheckTraitName, DuplicateCheck,
    DuplicateCheckTrait, PlanCheckAtUnitParameters, PlanDuplicateCheck, PlanDuplicateCheckTrait,
    check_at_unit_parameters_help, duplicate_check_help, duplicate_check_trait_help,
    plan_check_at_unit_parameters, plan_duplicate_check, plan_duplicate_check_trait,
};
pub use code::{CHECK_AT_UNIT_PARAMETERS, DUPLICATE_CHECK, DUPLICATE_CHECK_TRAIT};
