//! Recognizing a failure that only follows from a `#[derive(CgpData)]` that rejected a variant.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/driver/diagnostic-reshapes.md`.

use crate::diagnosis::{Cause, Leaf};

/// Whether every cause of a failure is an extensible-data trait that one of `rejected` lacks.
/// `rejected` names the enums whose own `#[derive(CgpData)]` failed on a variant, so such a
/// failure restates the derive's error.
///
/// Postcondition: `true` only when `causes` is non-empty and each cause's leaf is
/// [`Leaf::DataTraitUnimplemented`] whose owner, without its generic arguments, is in `rejected`.
pub fn follows_rejected_derive(causes: &[Cause], rejected: &[String]) -> bool {
    !causes.is_empty()
        && causes.iter().all(|cause| match &cause.leaf {
            Leaf::DataTraitUnimplemented { owner, .. } => {
                let base = owner.split('<').next().unwrap_or(owner);
                rejected.iter().any(|name| name == base)
            }
            _ => false,
        })
}
