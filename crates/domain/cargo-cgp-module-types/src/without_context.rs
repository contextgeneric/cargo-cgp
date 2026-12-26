//! The rustc-free model and wording for a module type without its context (`[CGP-E074]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/module-types.md`.

use cargo_cgp_plan::{ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy};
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

/// The coded header that replaces rustc's message for a module type without its context.
pub fn plan_module_type_without_context(mistake: &ModuleTypeWithoutContext) -> String {
    format!(
        "[{MODULE_TYPE_WITHOUT_CONTEXT}] the context of the module type `{}` cannot be inferred",
        mistake.name
    )
}

/// The note that says why the context is missing, when a CGP macro would have written it.
pub fn module_type_without_context_note(mistake: &ModuleTypeWithoutContext) -> Option<String> {
    let macro_call = mistake.macro_call.as_ref()?;
    Some(format!(
        "CGP's macros write the context of a module type into a body, but not inside the call of \
         another macro, such as this `{macro_call}!`"
    ))
}

/// The `help` that writes the context.
pub fn module_type_without_context_help(mistake: &ModuleTypeWithoutContext) -> String {
    let context = mistake.context.as_deref().unwrap_or("…");
    let others = ", _".repeat(mistake.params_after_context);
    let written = format!("`{}::<{context}{others}>`", mistake.written);
    match mistake.context {
        Some(_) => format!("write the context after the type's name, as {written}"),
        None => format!(
            "write the context after the type's name, as {written} with the context in place of `…`"
        ),
    }
}

/// Plans a module type without its context (`[CGP-E074]`).
#[cgp_impl(new PlanModuleTypeWithoutContext)]
impl ClassPlanner<ModuleTypeWithoutContext> {
    fn plan_class(&self, class: &ModuleTypeWithoutContext) -> ClassPlan {
        ClassPlan {
            header: plan_module_type_without_context(class),
            notes: module_type_without_context_note(class)
                .into_iter()
                .collect(),
            helps: vec![module_type_without_context_help(class)],
        }
    }

    fn span_policy(&self, _class: &ModuleTypeWithoutContext) -> SpanPolicy {
        SpanPolicy::Primary
    }
}
