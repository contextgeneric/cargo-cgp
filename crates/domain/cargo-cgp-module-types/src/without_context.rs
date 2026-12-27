//! The rustc-free model and wording for a module type without its context (`[CGP-E074]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/module-types.md`.

use cargo_cgp_plan::{
    ClassHelper, ClassHelperComponent, ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy,
};
use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

use crate::code::MODULE_TYPE_WITHOUT_CONTEXT;

/// `[CGP-E074]`: a body names a type of a module without its context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleTypeWithoutContext {
    /// The type, such as `Slot`.
    pub name: String,
    /// The path by which the body names the type, such as `Slot` or `super::Slot`.
    pub written: String,
    /// The context to write, when it is known, such as `App`.
    pub context: Option<String>,
    /// The number of type and const parameters that the type takes after its context.
    pub params_after_context: usize,
    /// The macro in whose call a CGP definition names the type, such as `matches`.
    pub macro_call: Option<String>,
}

/// Plans a module type without its context (`[CGP-E074]`), with a note on why the context is
/// missing where a CGP macro would have written it.
#[cgp_impl(new PlanModuleTypeWithoutContext)]
#[default_impl(ModuleTypeWithoutContext in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<ModuleTypeWithoutContext> {
    fn plan_class(&self, mistake: &ModuleTypeWithoutContext) -> ClassPlan {
        let why = mistake.macro_call.iter().map(|macro_call| {
            format!(
                "CGP's macros write the context of a module type into a body, but not inside the \
                 call of another macro, such as this `{macro_call}!`"
            )
        });
        ClassPlan {
            header: format!(
                "[{MODULE_TYPE_WITHOUT_CONTEXT}] the context of the module type `{}` cannot be inferred",
                mistake.name
            ),
            notes: why.collect(),
        }
    }

    fn span_policy(&self, _class: &ModuleTypeWithoutContext) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with a module type without its context: the type with the context written.
#[cgp_impl(new HelpModuleTypeWithoutContext)]
#[default_impl(ModuleTypeWithoutContext in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<ModuleTypeWithoutContext> {
    fn class_helps(&self, mistake: &ModuleTypeWithoutContext) -> Vec<String> {
        let context = mistake.context.as_deref().unwrap_or("…");
        let others = ", _".repeat(mistake.params_after_context);
        let written = format!("`{}::<{context}{others}>`", mistake.written);
        let help = match mistake.context {
            Some(_) => format!("write the context after the type's name, as {written}"),
            None => format!(
                "write the context after the type's name, as {written} with the context in place of `…`"
            ),
        };
        vec![help]
    }
}
