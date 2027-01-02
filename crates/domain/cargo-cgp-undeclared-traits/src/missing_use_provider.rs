//! The rustc-free model and wording for an inner provider a higher-order provider never imported.

use cargo_cgp_phrase::quoted_list;
use cargo_cgp_plan::{
    ClassHelper, ClassHelperComponent, ClassPlan, ClassPlanner, ClassPlannerComponent, SpanPolicy,
};
use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

/// An inner provider a higher-order provider's body calls (`inner::method(self)`) without importing
/// it, so the parameter carries no provider-trait bound.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingUseProvider {
    /// The inner provider parameter's name.
    pub inner: String,
    /// The provider trait to import it as, as `#[use_provider]` writes it: with the component's
    /// parameters after the context, which the attribute supplies (`AreaCalculator<Shape>`), each
    /// one the call does not give away written as the trait's own parameter name. `None` when the
    /// tool cannot write the bound, as for a trait with a lifetime or const parameter.
    pub provider_trait: Option<String>,
    /// The provider trait's parameters the call does not give away, named in `provider_trait` for
    /// the reader to replace.
    pub unresolved: Vec<String>,
}

/// Plans an inner provider used without `#[use_provider]` (`[CGP-E031]`). The header names the
/// inner provider rather than the generated `__Context__` that rustc's suggestion shows.
#[cgp_impl(new PlanMissingUseProvider)]
#[default_impl(MissingUseProvider in DefaultImpls1<ClassPlannerComponent>)]
impl ClassPlanner<MissingUseProvider> {
    fn plan_class(&self, missing: &MissingUseProvider) -> ClassPlan {
        ClassPlan {
            header: format!(
                "[{}] the inner provider `{}` is used but not imported",
                crate::code::INNER_PROVIDER_NOT_IMPORTED,
                missing.inner,
            ),
            notes: Vec::new(),
        }
    }

    fn span_policy(&self, _class: &MissingUseProvider) -> SpanPolicy {
        SpanPolicy::Primary
    }
}

/// Helps with an inner provider used without its import: the `#[use_provider]` that imports it,
/// which supplies the leading context argument the provider trait needs. There is no help when the
/// bound cannot be written.
#[cgp_impl(new HelpMissingUseProvider)]
#[default_impl(MissingUseProvider in DefaultImpls1<ClassHelperComponent>)]
impl ClassHelper<MissingUseProvider> {
    fn class_helps(&self, missing: &MissingUseProvider) -> Vec<String> {
        let Some(provider_trait) = missing.provider_trait.as_ref() else {
            return Vec::new();
        };
        let import = format!(
            "import it with `#[use_provider({}: {provider_trait})]`",
            missing.inner,
        );
        let help = match missing.unresolved.len() {
            0 => import,
            1 => format!(
                "{import}, with the type the call uses in place of {}",
                quoted_list(&missing.unresolved),
            ),
            _ => format!(
                "{import}, with the types the call uses in place of {}",
                quoted_list(&missing.unresolved),
            ),
        };
        vec![help]
    }
}
