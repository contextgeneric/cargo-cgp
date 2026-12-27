//! The rustc-free model and wording for a component requirement a provider does not declare
//! (`[CGP-E036]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/undeclared-requirements.md`.

use cargo_cgp_phrase::quoted_list;
use cargo_cgp_plan::{
    ClassHelper, ClassHelperComponent, ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy,
};
use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

use crate::code::UNDECLARED_REQUIREMENT;

/// The requirements a provider trait places on the context that a provider does not declare.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndeclaredRequirement {
    /// The provider trait whose `where` clause requires them (`Greeter`).
    pub provider_trait: String,
    /// The provider that does not declare them (`GreetHello`).
    pub provider: String,
    /// Each requirement, in the order in which the provider trait has them, which can differ from
    /// that of the component's source.
    pub requirements: Vec<Requirement>,
}

/// One requirement a provider does not declare.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Requirement {
    /// The required trait, with its arguments (`HasName`, `TagFor<u32>`).
    pub bound: String,
    /// How the provider declares it.
    pub declaration: Declaration,
}

/// How a provider declares a requirement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Declaration {
    /// With `#[uses(…)]`, of this bound (`TagFor<u32>`).
    Uses(String),
    /// With `#[use_type(…)]`, of the type of an abstract-type component (`HasErrorType.Error`).
    UseType(String),
    /// In no way that the tool can write.
    Unwritable,
}

/// Plans the requirements that a provider does not declare (`[CGP-E036]`).
#[cgp_impl(new PlanUndeclaredRequirement)]
#[default_impl(UndeclaredRequirement in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<UndeclaredRequirement> {
    fn plan_class(&self, undeclared: &UndeclaredRequirement) -> ClassPlan {
        let bounds: Vec<String> = undeclared
            .requirements
            .iter()
            .map(|requirement| requirement.bound.clone())
            .collect();
        let pronoun = if bounds.len() == 1 { "it" } else { "them" };
        ClassPlan {
            header: format!(
                "[{UNDECLARED_REQUIREMENT}] the provider trait `{}` requires {} of the context, but the provider `{}` does not declare {pronoun}",
                undeclared.provider_trait,
                quoted_list(&bounds),
                undeclared.provider,
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &UndeclaredRequirement) -> SpanPolicy {
        // The caret moves to the call of the macro that wrote the impl.
        SpanPolicy::PrimaryCallSite
    }
}

/// Helps with requirements that a provider does not declare: one `#[uses(…)]` for the traits it
/// declares, and one `#[use_type(…)]` for the abstract types it imports. There is no help when one
/// of the requirements has no declaration to write, since the others alone would pass for the whole
/// fix.
#[cgp_impl(new HelpUndeclaredRequirement)]
#[default_impl(UndeclaredRequirement in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<UndeclaredRequirement> {
    fn class_helps(&self, undeclared: &UndeclaredRequirement) -> Vec<String> {
        let mut uses: Vec<&str> = Vec::new();
        let mut imports: Vec<&str> = Vec::new();
        for requirement in &undeclared.requirements {
            match &requirement.declaration {
                Declaration::Uses(bound) => uses.push(bound),
                Declaration::UseType(import) => imports.push(import),
                Declaration::Unwritable => return Vec::new(),
            }
        }
        let mut helps = Vec::new();
        match uses.len() {
            0 => {}
            1 => helps.push(format!(
                "declare it as a dependency with `#[uses({})]`",
                uses[0]
            )),
            _ => helps.push(format!(
                "declare them as dependencies with `#[uses({})]`",
                uses.join(", ")
            )),
        }
        match imports.len() {
            0 => {}
            1 => helps.push(format!("import it with `#[use_type({})]`", imports[0])),
            _ => helps.push(format!(
                "import them with `#[use_type({})]`",
                imports.join(", ")
            )),
        }
        helps
    }
}
