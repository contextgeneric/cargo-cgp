//! The rustc-free model and wording for an undeclared-trait failure (`[CGP-E030]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/undeclared-traits.md`.

use cargo_cgp_phrase::quoted_list;
use cargo_cgp_plan::{
    ClassHelper, ClassHelperComponent, ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy,
};
use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

use crate::code::UNDECLARED_TRAIT;

/// A CGP trait that the body of a `#[cgp_fn]`, a `#[cgp_impl]`, or a `#[cgp_module]` calls without
/// declaring it as a dependency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndeclaredTrait {
    /// The trait's name (a CGP consumer trait, or a `#[cgp_fn]`/`#[blanket_trait]` blanket trait):
    /// the one that the module around the call has for it, or else that of its declaration.
    pub trait_name: String,
    /// The bound the body needs, as `#[uses(…)]` writes it: the trait with the arguments the call
    /// fixes (`CanFormatPair<(u32, u64)>`), each argument the call does not give away written as
    /// the trait's own parameter name. The trait has the module's name for it, or else its public
    /// one, and last arguments that equal their defaults are left out. `None` when the tool cannot
    /// write the bound at all.
    pub bound: Option<String>,
    /// The trait's parameters the call does not give away, named in `bound` for the reader to
    /// replace.
    pub unresolved: Vec<String>,
    /// Whether declaring `bound` would mend the call. The name that it has for the trait has to
    /// stand for it where the definition is, since an attribute with another name would not
    /// compile. It also must not be what the provider itself serves. A context that wires the
    /// provider would then lead back to it.
    pub is_advisable: bool,
}

/// Plans a trait that a CGP body uses without declaring it (`[CGP-E030]`). The header names what is
/// missing rather than the generated `__Context__` and its transitive `HasField` bound.
///
/// Postcondition: the header names the bound when it can be written and the call fixes every
/// argument, so calls that need one trait with other arguments have other headers. Otherwise it
/// names the trait alone, and a parameter for the reader to replace stands only in the help.
#[cgp_impl(new PlanUndeclaredTrait)]
#[default_impl(UndeclaredTrait in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<UndeclaredTrait> {
    fn plan_class(&self, undeclared: &UndeclaredTrait) -> ClassPlan {
        let missing = match &undeclared.bound {
            Some(bound) if undeclared.unresolved.is_empty() => bound,
            _ => &undeclared.trait_name,
        };
        ClassPlan {
            header: format!(
                "[{UNDECLARED_TRAIT}] the trait `{missing}` is used but not declared as a dependency"
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &UndeclaredTrait) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with a trait that a body uses without declaring it: the `#[uses(…)]` that makes it a bound
/// on the generated context, so the call can resolve. A parameter that the call does not give away
/// stays named, and the help says to replace it. There is no help when the bound cannot be written,
/// or when declaring it would not mend the call.
#[cgp_impl(new HelpUndeclaredTrait)]
#[default_impl(UndeclaredTrait in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<UndeclaredTrait> {
    fn class_helps(&self, undeclared: &UndeclaredTrait) -> Vec<String> {
        let Some(bound) = undeclared
            .bound
            .as_ref()
            .filter(|_| undeclared.is_advisable)
        else {
            return Vec::new();
        };
        let declare = format!("declare it as a dependency with `#[uses({bound})]`");
        let help = match undeclared.unresolved.len() {
            0 => declare,
            1 => format!(
                "{declare}, with the type the call uses in place of {}",
                quoted_list(&undeclared.unresolved),
            ),
            _ => format!(
                "{declare}, with the types the call uses in place of {}",
                quoted_list(&undeclared.unresolved),
            ),
        };
        vec![help]
    }
}
