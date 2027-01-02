//! The question of whether `#[cgp_auto_dispatch]` implements a trait for enums.

use cargo_cgp_facts::HasDefIdType;
use cgp::prelude::*;

/// Telling a trait that `#[cgp_auto_dispatch]` dispatches from any other.
#[cgp_component(AutoDispatchRecognizer)]
#[prefix(@cargo_cgp.dispatch in DefaultNamespace)]
#[use_type(HasDefIdType.DefId)]
pub trait CanRecognizeAutoDispatch {
    /// Whether the trait `trait_did` has an impl for a type parameter that asks for a dispatch
    /// walk, as `#[cgp_auto_dispatch]` writes one. A component of `#[derive_dispatch]` has none:
    /// its walk is behind the provider `UseDispatch`.
    fn is_auto_dispatch_trait(&self, trait_did: DefId) -> bool;
}
