//! The reshape of a class of mistake, worded by the context.

use cargo_cgp_plan::{CanHelpClass, CanPlanClass};
use cgp::prelude::*;

use crate::HasReshapeType;

/// The reshape of a `class` whose plan has its helps, over the spans that stay for it.
#[cgp_fn]
#[uses(CanPlanClass<Class>)]
#[use_type(HasReshapeType.Reshape)]
pub fn reshape_of<Class>(&self, class: &Class) -> Reshape {
    Self::new_reshape(self.plan_class(class), Vec::new(), self.span_policy(class))
}

/// The reshape of `class`: its plan and its helps, over the spans that stay for it.
#[cgp_fn]
#[uses(CanPlanClass<Class>, CanHelpClass<Class>)]
#[use_type(HasReshapeType.Reshape)]
pub fn reshape_class<Class>(&self, class: &Class) -> Reshape {
    Self::new_reshape(
        self.plan_class(class),
        self.class_helps(class),
        self.span_policy(class),
    )
}
