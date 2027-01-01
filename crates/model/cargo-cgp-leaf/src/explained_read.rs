//! Leaving out the read of a field that another cause explains.

use cargo_cgp_bounds::AbstractTypeBound;
use cargo_cgp_cause::Causes;
use cargo_cgp_fields::{CopiedFieldFix, CopiedFieldNotCopy, ReadAs};

use crate::{Leaf, RealLeaf};

/// The bound that the read of a field by a copy needs, as the cause in an abstract type names it.
const COPY: &str = "Copy";

/// `causes` without each field that cannot be copied because the abstract type that it is read as
/// is bound to a type without `Copy`.
///
/// Such a read has no mistake of its own. The field has the type that the context chose, and once
/// that type is `Copy`, so is the field. To borrow or to clone the field, as its `help` says, would
/// leave the cause in the abstract type.
///
/// Postcondition: a read goes exactly when a cause says that the same abstract type of the same
/// context requires `Copy`. Every other cause stays, in its order.
pub fn without_explained_reads(causes: &Causes<RealLeaf>) -> Causes<RealLeaf> {
    let explains = |read: &ReadAs, leaf: &Leaf| {
        matches!(leaf, Leaf::AbstractTypeBound(AbstractTypeBound {
            name, trait_name, context, required, ..
        }) if (name, trait_name, context) == (&read.name, &read.trait_name, &read.context)
            && required == COPY)
    };
    causes.filtered(|leaf| {
        let Leaf::CopiedFieldNotCopy(CopiedFieldNotCopy {
            fix:
                CopiedFieldFix {
                    read_as: Some(read),
                    ..
                },
            ..
        }) = leaf
        else {
            return true;
        };
        !causes.iter().any(|cause| explains(read, &cause.leaf))
    })
}
