//! The reshape of a class of mistake, worded by the context.

use cargo_cgp_error_processing::{CanPlanClass, ClassPlanner, PlanBesideFix};
use cgp::prelude::*;

use crate::emitter::pipeline::{HasReshapeType, Suggestion};

/// The reshape of `class`: its plan, over the spans that stay for it, without a fix.
#[cgp_fn]
#[uses(CanPlanClass<Class>)]
#[use_type(HasReshapeType.Reshape)]
pub fn reshape_of<Class>(&self, class: &Class) -> Reshape {
    Self::new_reshape(self.plan_class(class), self.span_policy(class))
}

/// The reshape of `class` with `fix`, which carries what the class's helps name, so the plan leaves
/// them out.
#[cgp_fn]
#[uses(CanPlanClass<Class>)]
#[use_type(HasReshapeType.{Reshape, open Suggestion})]
pub fn reshape_beside_fix<Class>(&self, class: &Class, fix: Suggestion) -> Reshape {
    let plan = <PlanBesideFix as ClassPlanner<Self, Class>>::plan_class(self, class);
    Self::new_reshape_with_fix(plan, self.span_policy(class), fix)
}
