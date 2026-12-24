#![doc = include_str!("../README.md")]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

mod code;
mod signals;
mod wiring_name;

pub use code::{
    CGP_IMPL_PROVIDER_NOT_DECLARED, COMPONENT_NOT_IMPORTED, CONSUMER_TRAIT_AS_KEY,
    DERIVED_COMPONENT_NAME, KEY_NAMES_NO_COMPONENT, PATH_TYPE_NOT_DECLARED, PROVIDER_NOT_DECLARED,
};
pub use signals::{is_missing_type_parameter_help_text, unresolved_type_in_module};
pub use wiring_name::{
    COMPONENT_IMPORT_FIX_MESSAGE, CgpImplProviderNotDeclared, ComponentNotImported,
    ComponentNotInModule, ConsumerTraitAsKey, DerivedComponentName, KeyNamesNoComponent,
    PathTypeNotDeclared, PlanCgpImplProviderNotDeclared, PlanComponentNotImported,
    PlanComponentNotInModule, PlanConsumerTraitAsKey, PlanDerivedComponentName,
    PlanKeyNamesNoComponent, PlanPathTypeNotDeclared, PlanProviderNotDeclared, ProviderNotDeclared,
    UnresolvedWiringName, cgp_impl_provider_not_declared_help, component_import_line,
    component_not_imported_help, component_not_in_module_help, component_not_in_module_note,
    consumer_trait_as_key_help, derived_component_name_fix_message, derived_component_name_help,
    derived_component_name_note, key_names_no_component_help, path_type_not_declared_help,
    plan_cgp_impl_provider_not_declared, plan_component_not_imported, plan_component_not_in_module,
    plan_consumer_trait_as_key, plan_derived_component_name, plan_key_names_no_component,
    plan_path_type_not_declared, plan_provider_not_declared, provider_not_declared_help,
};
