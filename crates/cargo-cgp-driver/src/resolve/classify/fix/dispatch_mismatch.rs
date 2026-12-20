//! What gives the associated type of a variant that a dispatch walk's step reaches.

use cargo_cgp_error_processing::DispatchMismatchOwner;
use rustc_middle::ty::{self, Ty, TyCtxt, Upcast as _};

use crate::config::{CGP_COMPONENT_CRATE, USE_CONTEXT_TYPE};
use crate::resolve::query::{
    consumer_of_provider, dispatch_walk_method, impl_where_obligations, is_auto_dispatch_trait,
    is_cgp_item, is_local_adt, is_provider_trait,
};

/// The most impls [`wired_provider`] follows from `UseContext` to the provider the context wires:
/// the consumer, the delegation, a redirect, and the provider, with room for a namespace's hops.
const MAX_HOPS: usize = 8;

/// The owner to name and what gives the type, for a projection mismatch on `mismatch_trait` below
/// `parent`, a dispatch walk's step, or `None` when `parent` is not one.
///
/// Under `#[cgp_auto_dispatch]`, the trait is the dispatched trait, so the payload's own impl
/// gives the type. A mismatch on any other trait that is not a provider trait gives `None`. Under
/// `#[derive_dispatch]`, the trait is the component's provider trait, and its `Self` is
/// `UseDispatch`'s inner provider. That provider is `UseContext` by default, which names no
/// implementation, so the owner becomes the provider the context wires for the payload. When that
/// provider is not found, the result is `None`, and the leaf keeps `UseContext`.
pub fn dispatch_mismatch_owner<'tcx>(
    tcx: TyCtxt<'tcx>,
    mismatch_trait: ty::TraitRef<'tcx>,
    parent: Option<ty::TraitRef<'tcx>>,
) -> Option<(Ty<'tcx>, DispatchMismatchOwner)> {
    dispatch_walk_method(tcx, parent?.def_id)?;
    let owner = tcx.erase_and_anonymize_regions(mismatch_trait.self_ty());
    if !is_provider_trait(tcx, mismatch_trait.def_id) {
        // Another trait's type, such as a payload's `HasErrorType` under receiver dispatch, comes
        // from the enum rather than the first variant.
        return is_auto_dispatch_trait(tcx, mismatch_trait.def_id)
            .then_some((owner, DispatchMismatchOwner::PayloadImpl));
    }
    let is_use_context = matches!(
        owner.kind(),
        ty::Adt(def, _) if is_cgp_item(tcx, def.did(), USE_CONTEXT_TYPE, CGP_COMPONENT_CRATE)
    );
    let provider = if is_use_context {
        wired_provider(tcx, mismatch_trait)?
    } else {
        owner
    };
    Some((provider, DispatchMismatchOwner::Provider))
}

/// The provider of the checked crate that `start`, a provider-trait obligation on `UseContext`,
/// reaches through the context's wiring, or `None` when none is reached within [`MAX_HOPS`].
///
/// Each hop takes the impl's clause of the provider trait or its consumer trait that differs from
/// the current one: the context's consumer impl, its delegation to the wired entry, and a redirect
/// to the entry under the path. The context's own obligations and an aggregate provider's are
/// passed over, so the first local type in the provider's position with an impl of the trait of its
/// own is the provider wired for the payload.
fn wired_provider<'tcx>(tcx: TyCtxt<'tcx>, start: ty::TraitRef<'tcx>) -> Option<Ty<'tcx>> {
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
        // An aggregate provider reaches the trait only through its delegation blanket, so the
        // walk continues into its own wiring until a type with an impl of its own.
        if next.def_id() == provider_trait
            && self_ty != context
            && is_local_adt(self_ty)
            && tcx
                .non_blanket_impls_for_ty(provider_trait, self_ty)
                .next()
                .is_some()
        {
            return Some(self_ty);
        }
        current = next;
    }
    None
}
