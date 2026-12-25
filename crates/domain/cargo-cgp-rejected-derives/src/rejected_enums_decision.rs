//! Deciding which enums a `#[derive(CgpData)]` rejected.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/rejected-derives.md`.

use cargo_cgp_facts::{CanNameItem, CanReadByteRange, HasDefIdType, HasSpanType};
use cgp::prelude::*;

use crate::{CanListLocalEnums, HasLocalEnumType, LocalEnum};

/// The names of the program's enums whose `#[derive(CgpData)]` rejected a variant. `rejections` are
/// the places of the derive's errors, each of which covers the whole variant.
///
/// An enum counts when one of `rejections` covers one of the places in its `variant_names`. So two
/// enums that a macro of the program writes at one place count together, whichever derive failed.
/// An enum has its name without its path, so another enum of that name reads the same. The names
/// stand in the order of [`local_enums`](CanListLocalEnums::local_enums).
#[cgp_fn]
#[uses(CanListLocalEnums, CanReadByteRange, CanNameItem)]
#[use_type(HasSpanType.Span, HasDefIdType.DefId, HasLocalEnumType.{open LocalEnum})]
pub fn rejected_enums(&self, rejections: &[Span]) -> Vec<String> {
    let enums: Vec<LocalEnum> = self.local_enums();
    let is_rejected = |name: &Span| {
        rejections
            .iter()
            .any(|&rejection| Self::byte_range(rejection).contains(Self::byte_range(*name)))
    };
    enums
        .into_iter()
        .filter(|declared| declared.variant_names.iter().any(is_rejected))
        .map(|declared| self.item_name(declared.enum_did))
        .collect()
}
