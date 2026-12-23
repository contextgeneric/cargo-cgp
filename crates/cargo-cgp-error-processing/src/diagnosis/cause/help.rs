//! The helps that a cause calls for, and the headline it shares.

use cgp::prelude::*;

use crate::diagnosis::wording::{Grouped, Help};

/// What a block says of a cause beside its sentence: the fixes it calls for, and how a headline
/// states it together with others. A context that wires an enum of causes to
/// [`UseDispatch`](cgp::core::component::UseDispatch) answers for the payload of its variant.
#[cgp_component(CauseHelper)]
#[derive_dispatch]
pub trait CanHelpCause<Cause> {
    /// The helps that `cause` calls for: a near miss first, since a slipped name is the likelier
    /// mistake, then the fix that the cause itself states. Empty for a cause whose fix the tool
    /// does not word.
    fn cause_helps(&self, #[dispatch] cause: &Cause) -> Vec<Help>;

    /// The group in which a headline states `cause` together with others, or `None` for a cause
    /// that is never stated together with another. Each such group has an item, since a merged
    /// headline lists what its causes add.
    fn shared_lead(&self, #[dispatch] cause: &Cause) -> Option<Grouped>;
}

/// For a cause without a fix to word, which no headline states together with another.
#[cgp_impl(new NoHelp)]
impl<Cause> CauseHelper<Cause> {
    fn cause_helps(&self, _cause: &Cause) -> Vec<Help> {
        Vec::new()
    }

    fn shared_lead(&self, _cause: &Cause) -> Option<Grouped> {
        None
    }
}
