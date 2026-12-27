//! The reshape of a class of mistake, worded by the context.

use cargo_cgp_plan::CanPlanClass;
use cgp::prelude::*;

use crate::HasReshapeType;

/// The reshape of `class`: its plan, over the spans that stay for it.
#[cgp_fn]
#[uses(CanPlanClass<Class>)]
#[use_type(HasReshapeType.Reshape)]
pub fn reshape_of<Class>(&self, class: &Class) -> Reshape {
    Self::new_reshape(self.plan_class(class), self.span_policy(class))
}
