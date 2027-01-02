//! The helps that a cause calls for.

use cgp::prelude::*;

use crate::Help;

/// The fixes that a cause calls for. No headline and no note reads them. A context that wires an
/// enum of causes to [`UseDispatch`](cgp::core::component::UseDispatch) answers for the payload of
/// its variant.
#[cgp_component(CauseHelper)]
#[prefix(@cargo_cgp.wording in DefaultNamespace)]
#[derive_dispatch]
pub trait CanHelpCause<Cause> {
    /// The helps that `cause` calls for: a near miss first, since a slipped name is the likelier
    /// mistake, then the fix that the cause itself states. Empty for a cause whose fix the tool
    /// does not word.
    fn cause_helps(&self, #[dispatch] cause: &Cause) -> Vec<Help>;
}

/// For a cause without a fix to word.
#[cgp_impl(new NoHelp)]
impl<Cause> CauseHelper<Cause> {
    fn cause_helps(&self, _cause: &Cause) -> Vec<Help> {
        Vec::new()
    }
}
