//! The questions of whether a trait is a builder step, and of what the step builds.

use cgp::prelude::*;

use crate::{HasDefIdType, HasTyType};

/// What a builder step builds, over the context's types.
#[cgp_module(HasBuilderStepMarkerType)]
#[use_type(HasTyType.Ty)]
pub mod builder_step_types {
    use super::HasTyType;

    /// The marker that a builder step's trait carries, with what the step builds.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum BuilderStepMarker {
        /// A step of `#[builder]` that sets one field, with the type-level name of the field.
        Field(Ty),
        /// A step of `#[builder]` that sets every field of a record, with the record.
        Record(Ty),
        /// A chain of steps, from `#[cgp_builder]`.
        Composite,
    }
}

/// Reading what a builder step builds.
#[cgp_component(BuilderStepReader)]
#[use_type(HasDefIdType.DefId, HasBuilderStepMarkerType.BuilderStepMarker)]
pub trait CanReadBuilderStep {
    /// What the builder step whose trait is `trait_did` builds, or `None` when `trait_did` is no
    /// step of `#[builder]` or `#[cgp_builder]`. A program's own trait that builds a field is none.
    fn builder_step_marker(&self, trait_did: DefId) -> Option<BuilderStepMarker>;
}

/// Naming the method that runs a builder step.
#[cgp_component(BuilderStepMethodNamer)]
#[use_type(HasDefIdType.DefId)]
pub trait CanNameBuilderStepMethod {
    /// The name of the method of the builder step whose trait is `trait_did`, such as
    /// `build_config`, or `None` when `trait_did` is no builder step.
    fn builder_step_method(&self, trait_did: DefId) -> Option<String>;
}
