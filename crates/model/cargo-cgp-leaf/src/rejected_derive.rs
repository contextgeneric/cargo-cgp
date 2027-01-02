//! Recognizing a failure that only follows from a `#[derive(CgpData)]` that rejected a variant.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/rejected-derives.md`.

use cargo_cgp_cause::Cause;
use cargo_cgp_data::DataTraitUnimplemented;

use crate::{Leaf, RealLeaf};

/// Whether every cause of a failure is an extensible-data trait that one of `rejected` lacks.
/// `rejected` are the enums whose own `#[derive(CgpData)]` failed on a variant, so such a failure
/// restates the derive's error. Each is given as the compiler's messages write its type, without
/// generic arguments: `Shape`, or `shapes::Shape` where another type has the name.
///
/// Postcondition: `true` exactly when `causes` is non-empty and each cause's leaf is
/// [`Leaf::DataTraitUnimplemented`] whose owner is one of `rejected`, with or without generic
/// arguments behind it.
pub fn follows_rejected_derive(causes: &[Cause<RealLeaf>], rejected: &[String]) -> bool {
    !causes.is_empty()
        && causes.iter().all(|cause| match &cause.leaf {
            Leaf::DataTraitUnimplemented(DataTraitUnimplemented { owner, .. }) => {
                rejected.iter().any(|path| is_type_at(owner, path))
            }
            _ => false,
        })
}

/// Whether the type `ty`, as the compiler prints it, is the one at `path`, whatever its generic
/// arguments are.
fn is_type_at(ty: &str, path: &str) -> bool {
    ty.strip_prefix(path)
        .is_some_and(|arguments| arguments.is_empty() || arguments.starts_with('<'))
}
