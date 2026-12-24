//! What gives the associated type of a variant that a dispatch walk's step reaches.

use cargo_cgp_bounds::{
    DispatchedOwner, DispatchedOwnerFinder, DispatchedOwnerFinderComponent, HasDispatchedOwnerType,
};
use cargo_cgp_dispatch::{
    DispatchMismatchFacts, DispatchMismatchShape, WiringHop, WiringHopFacts,
    dispatch_mismatch_shape, wiring_hop,
};
use cargo_cgp_facts::{HasDefIdType, HasTraitRefType, HasTyType};
use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, USE_CONTEXT_TYPE};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt, Upcast as _};
use rustc_span::def_id::DefId;

use crate::resolve::query::{
    HasTcx, RustcFactTypes, consumer_of_provider, dispatch_walk_method, impl_where_obligations,
    is_auto_dispatch_trait, is_cgp_item, is_local_adt, is_provider_trait,
};

/// The most impls [`wired_owner`] follows from `UseContext` to what the context wires:
/// the consumer, the delegation, a redirect, and the provider, with room for a namespace's hops.
const MAX_HOPS: usize = 8;

/// Decides over the facts that [`dispatch_mismatch_owner`] reads.
#[cgp_impl(new SearchDispatchedOwner)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasDispatchedOwnerType.{open DispatchedOwner},
)]
impl<'tcx> DispatchedOwnerFinder {
    fn dispatched_owner(&self, bound: TraitRef, parent: TraitRef) -> Option<DispatchedOwner> {
        dispatch_mismatch_owner(self.tcx(), bound, parent)
    }
}

/// The owner to name and what gives the type, for a projection mismatch on `mismatch_trait` below
/// `parent`, a dispatch walk's step, or `None` when `parent` is not one.
/// [`dispatch_mismatch_shape`] decides the case over the facts read here, and [`wiring_hop`] each
/// hop of the search.
///
/// Under `#[cgp_auto_dispatch]`, the trait is the dispatched trait, so the payload's own impl
/// gives the type. A mismatch on any other trait that is not a provider trait gives `None`. Under
/// `#[derive_dispatch]`, the trait is the component's provider trait, and its `Self` is
/// `UseDispatch`'s inner provider. That provider is `UseContext` by default, which names no
/// implementation. The owner is then what gives the type through the context's wiring: the
/// provider wired for the payload, or under receiver dispatch the payload's own impl of the
/// consumer trait. When the search finds neither, the result is `None`, and the leaf keeps
/// `UseContext`.
pub fn dispatch_mismatch_owner<'tcx>(
    tcx: TyCtxt<'tcx>,
    mismatch_trait: ty::TraitRef<'tcx>,
    parent: ty::TraitRef<'tcx>,
) -> Option<DispatchedOwner<RustcFactTypes<'tcx>>> {
    dispatch_walk_method(tcx, parent.def_id)?;
    let owner = tcx.erase_and_anonymize_regions(mismatch_trait.self_ty());
    let facts = DispatchMismatchFacts {
        provider_trait: is_provider_trait(tcx, mismatch_trait.def_id),
        auto_dispatch_trait: is_auto_dispatch_trait(tcx, mismatch_trait.def_id),
        on_use_context: matches!(
            owner.kind(),
            ty::Adt(def, _) if is_cgp_item(tcx, def.did(), USE_CONTEXT_TYPE, CGP_COMPONENT_CRATE)
        ),
    };
    match dispatch_mismatch_shape(facts) {
        DispatchMismatchShape::Owner(kind) => Some(DispatchedOwner::<RustcFactTypes<'_>> {
            owner,
            kind,
            trait_did: mismatch_trait.def_id,
        }),
        DispatchMismatchShape::SearchWiring => wired_owner(tcx, mismatch_trait),
        DispatchMismatchShape::FromEnum => None,
    }
}

/// What `start`, a provider-trait obligation on `UseContext`, reaches through the context's wiring:
/// a provider of the checked crate, or the context's own impl of the consumer trait, as a payload
/// under receiver dispatch has. `None` when neither is reached within [`MAX_HOPS`].
///
/// Each hop takes the impl's clause of the provider trait or its consumer trait that differs from
/// the current one: the context's consumer impl, its delegation to the wired entry, and a redirect
/// to the entry under the path. The context's own obligations and an aggregate provider's are
/// passed over, so the first local type in the provider's position with an impl of the trait of its
/// own is the provider wired for the payload. A context with an impl of the consumer trait of its
/// own gives the type through that impl.
///
/// Precondition: `start`'s `Self` is `UseContext`, whose impl reaches the context's consumer.
/// Postcondition (assumed from the shape of CGP's routing impls): a returned owner's own impl of
/// the returned trait is the impl whose associated type the projection reads.
fn wired_owner<'tcx>(
    tcx: TyCtxt<'tcx>,
    start: ty::TraitRef<'tcx>,
) -> Option<DispatchedOwner<RustcFactTypes<'tcx>>> {
    let provider_trait = start.def_id;
    let consumer = consumer_of_provider(tcx, provider_trait, None);
    let context = tcx.erase_and_anonymize_regions(start.args.types().nth(1)?);
    let mut current: ty::PolyTraitClause<'tcx> = ty::Binder::dummy(start).upcast(tcx);
    for _ in 0..MAX_HOPS {
        let erased = tcx.erase_and_anonymize_regions(current);
        let next = impl_where_obligations(tcx, current)?
            .into_iter()
            .find(|child| {
                let did = child.def_id();
                (did == provider_trait || Some(did) == consumer)
                    && tcx.erase_and_anonymize_regions(*child) != erased
            })?;
        let self_ty = tcx.erase_and_anonymize_regions(next.skip_binder().self_ty());
        let facts = WiringHopFacts {
            consumer_hop: Some(next.def_id()) == consumer,
            provider_hop: next.def_id() == provider_trait,
            on_context: self_ty == context,
            own_impl: is_local_adt(self_ty)
                && tcx
                    .non_blanket_impls_for_ty(next.def_id(), self_ty)
                    .next()
                    .is_some(),
        };
        if let WiringHop::Found(kind) = wiring_hop(facts) {
            return Some(DispatchedOwner::<RustcFactTypes<'_>> {
                owner: self_ty,
                kind,
                trait_did: next.def_id(),
            });
        }
        current = next;
    }
    None
}
