//! Telling a cause's identity from its `help` facts.

use cgp::prelude::*;

/// Resetting the facts that a cause carries for its `help`s alone. What is left is the cause's
/// identity: two causes are the same cause exactly when their cleared forms are equal.
///
/// Property: for all c, clearing c changes neither its sentence nor its code, and clearing it again
///   changes nothing.
#[cgp_component(FixClearer)]
pub trait CanClearFix<Cause> {
    /// Reset the `help` facts of `cause`.
    fn clear_fix(&self, cause: &mut Cause);
}
