//! Finding the payload whose impl gives an associated type that a macro passes on.

use cargo_cgp_facts::{CanResolveProjection, HasDefIdType, HasTyType};
use cgp::prelude::*;

use crate::{CanFindPayloadImpl, CanReadFirstPayload};

/// The most enums that a search opens. An enum inside another one is seldom more than two deep, and
/// the limit ends the search in one that holds itself, which the compiler rejects elsewhere.
const MAX_ENUMS: usize = 8;

/// The type whose impl gives the associated types of the trait `trait_did` for `payload`.
///
/// `#[cgp_auto_dispatch]` implements the trait for an enum of extensible data, and takes the
/// associated types from the payload of its first variant. So the search goes from such an enum to
/// that payload, and on from there.
///
/// Postcondition: it is `payload` itself where an impl of the trait is written for the kind of that
/// type, and where that is no enum whose first variant holds one value. Otherwise it is a type that
/// the first variants lead to, with its associated types resolved.
///
/// Precondition: `payload` implements the trait.
#[cgp_fn(CanFindTypeGiver)]
#[uses(CanFindPayloadImpl, CanReadFirstPayload, CanResolveProjection)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub fn type_giver(&self, trait_did: DefId, payload: Ty) -> Ty {
    let mut giver = payload;
    for _ in 0..MAX_ENUMS {
        if self.payload_has_impl_of(trait_did, giver) {
            break;
        }
        let first = self.first_payload(giver);
        let Some(first) = first.and_then(|first| self.resolve_projection(first)) else {
            break;
        };
        giver = first;
    }
    giver
}
