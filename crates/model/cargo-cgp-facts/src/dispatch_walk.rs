//! The questions of how a value of an enum reaches the impl for its variant.

use cgp::prelude::*;

use crate::{HasDefIdType, HasTyType};

/// Reading which method a dispatch walk runs.
#[cgp_component(DispatchWalkReader)]
#[use_type(HasDefIdType.DefId)]
pub trait CanReadDispatchWalk {
    /// The method that the walk `trait_did` runs on a variant's payload, or `None` when `trait_did`
    /// is no walk. A walk is the hidden trait by which `#[derive_dispatch]` and
    /// `#[cgp_auto_dispatch]` try the variants of an enum one after the other.
    fn dispatch_walk_method(&self, trait_did: DefId) -> Option<String>;
}

/// Reading which variant a step of a dispatch walk tries.
#[cgp_component(DispatchStepReader)]
#[use_type(HasTyType.Ty)]
pub trait CanReadDispatchStep {
    /// The name of the variant that a walk tries on a value of the type `ty`, and the type of its
    /// payload with the lifetimes erased, or `None` when `ty` lists no variants. The type lists
    /// those that the walk has not tried, and the first is the one it tries.
    fn dispatch_step_payload(&self, ty: Ty) -> Option<(String, Ty)>;
}
