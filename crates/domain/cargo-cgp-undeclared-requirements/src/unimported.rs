//! The rustc-free model and wording for an abstract type used but not imported (`[CGP-E035]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/undeclared-requirements.md`.

use cargo_cgp_plan::{
    ClassHelper, ClassHelperComponent, ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy,
};
use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

use crate::code::ABSTRACT_TYPE_NOT_IMPORTED;

/// An abstract type a CGP definition uses without importing it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnimportedAbstractType {
    /// The associated type's name, as the definition uses it (`Error`).
    pub type_name: String,
    /// The abstract-type trait that declares it (`HasErrorType`), by the name that the import
    /// takes.
    pub trait_name: String,
}

/// Plans an abstract type used without `#[use_type]` (`[CGP-E035]`).
#[cgp_impl(new PlanUnimportedAbstractType)]
#[default_impl(UnimportedAbstractType in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<UnimportedAbstractType> {
    fn plan_class(&self, unimported: &UnimportedAbstractType) -> ClassPlan {
        ClassPlan {
            header: format!(
                "[{ABSTRACT_TYPE_NOT_IMPORTED}] the abstract type `{}` is used but not imported",
                unimported.type_name,
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &UnimportedAbstractType) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with an abstract type used without an import: the `#[use_type(…)]` that imports it.
#[cgp_impl(new HelpUnimportedAbstractType)]
#[default_impl(UnimportedAbstractType in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<UnimportedAbstractType> {
    fn class_helps(&self, unimported: &UnimportedAbstractType) -> Vec<String> {
        vec![format!(
            "import it with `#[use_type({}.{})]`",
            unimported.trait_name, unimported.type_name,
        )]
    }
}
