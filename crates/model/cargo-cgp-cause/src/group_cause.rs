//! The headline that a cause shares with others.

use cgp::prelude::*;

use crate::Grouped;

/// How a headline states a cause together with others. A context that wires an enum of causes to
/// [`UseDispatch`](cgp::core::component::UseDispatch) answers for the payload of its variant.
#[cgp_component(CauseGrouper)]
#[prefix(@cargo_cgp.wording in DefaultNamespace)]
#[derive_dispatch]
pub trait CanGroupCause<Cause> {
    /// The groups in which a headline can state `cause` together with others, from the narrowest to
    /// the widest. Empty for a cause that is never stated together with another. Each group has an
    /// item, since a merged headline lists what its causes add.
    fn shared_leads(&self, #[dispatch] cause: &Cause) -> Vec<Grouped>;
}

/// For a cause that no headline states together with another.
#[cgp_impl(new NeverGrouped)]
impl<Cause> CauseGrouper<Cause> {
    fn shared_leads(&self, _cause: &Cause) -> Vec<Grouped> {
        Vec::new()
    }
}
