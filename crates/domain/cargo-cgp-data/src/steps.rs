//! Gathering the builder steps that a `help` names.

use cargo_cgp_facts::HasTyType;
use cgp::prelude::*;

use crate::{FieldSteps, StepsFix};

/// Listing the builder steps that set a field.
#[cgp_component(FieldStepLister)]
#[prefix(@cargo_cgp.data in DefaultNamespace)]
#[use_type(HasTyType.Ty)]
pub trait CanListFieldSteps {
    /// The methods of the builder steps of this crate that set the field `name` of the struct
    /// `target` on a builder, in the order of their definitions. A tuple's field goes by its
    /// position, such as `0`.
    ///
    /// A step for one field sets the field of that name, and a step for the fields of a record sets
    /// each of them. A step counts when the type that it gives the field is the field's own, with
    /// the lifetimes left out and an associated type taken for the type that it stands for. Where
    /// that type holds a type or constant parameter of the step, some choice of the parameters has
    /// to give the field's type, whether or not it meets their bounds. A step counts too when the
    /// compiler cannot settle that, or when its impl states no type. These are left out: a step
    /// that starts a build, a chain of steps, and a program's own trait that builds a field.
    ///
    /// The list is empty when `target` is no struct that declares the field.
    fn field_steps(&self, target: Ty, name: &str) -> Vec<String>;
}

/// The steps that set each of `names` on the struct `target`, in the order of `names`, for a call
/// `before` that needs them.
#[cgp_fn(CanGatherSteps)]
#[uses(CanListFieldSteps)]
#[use_type(HasTyType.Ty)]
pub fn steps_fix(&self, target: Ty, names: &[String], before: Option<String>) -> StepsFix {
    let fields = names.iter().map(|name| FieldSteps {
        field: name.clone(),
        steps: self.field_steps(target, name),
    });
    StepsFix {
        fields: fields.collect(),
        before,
    }
}
