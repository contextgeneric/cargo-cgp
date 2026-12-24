//! Recognizing a failure that only follows from a `#[derive(CgpData)]` that rejected a variant.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/rejected-derives.md`.

use cargo_cgp_cause::Cause;
use cargo_cgp_data::DataTraitUnimplemented;

use crate::diagnosis::{Leaf, RealLeaf};

/// Whether every cause of a failure is an extensible-data trait that one of `rejected` lacks.
/// `rejected` names the enums whose own `#[derive(CgpData)]` failed on a variant, so such a
/// failure restates the derive's error.
///
/// Postcondition: `true` only when `causes` is non-empty and each cause's leaf is
/// [`Leaf::DataTraitUnimplemented`] whose owner's name, without its module path and its generic
/// arguments, is in `rejected`. rustc prints the owner with its path when two types share its
/// name, while `rejected` holds bare names.
pub fn follows_rejected_derive(causes: &[Cause<RealLeaf>], rejected: &[String]) -> bool {
    !causes.is_empty()
        && causes.iter().all(|cause| match &cause.leaf {
            Leaf::DataTraitUnimplemented(DataTraitUnimplemented { owner, .. }) => {
                let base = owner.split('<').next().unwrap_or(owner);
                let name = base.rsplit("::").next().unwrap_or(base);
                rejected.iter().any(|rejected| rejected == name)
            }
            _ => false,
        })
}
