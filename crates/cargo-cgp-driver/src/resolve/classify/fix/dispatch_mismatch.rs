//! What gives the associated type of a variant that a dispatch walk's step reaches.

use cargo_cgp_error_processing::DispatchMismatchOwner;
use rustc_middle::ty::{self, Ty, TyCtxt, Upcast as _};
use rustc_span::def_id::DefId;

use crate::config::{CGP_COMPONENT_CRATE, USE_CONTEXT_TYPE};
use crate::resolve::query::{
    consumer_of_provider, dispatch_walk_method, impl_where_obligations, is_auto_dispatch_trait,
    is_cgp_item, is_local_adt, is_provider_trait,
};

/// The most impls [`wired_owner`] follows from `UseContext` to what the context wires:
/// the consumer, the delegation, a redirect, and the provider, with room for a namespace's hops.
const MAX_HOPS: usize = 8;

/// The owner to name and what gives the type, for a projection mismatch on `mismatch_trait` below
/// `parent`, a dispatch walk's step, or `None` when `parent` is not one.
///
/// Under `#[cgp_auto_dispatch]`, the trait is the dispatched trait, so the payload's own impl
/// gives the type. A mismatch on any other trait that is not a provider trait gives `None`. Under
/// `#[derive_dispatch]`, the trait is the component's provider trait, and its `Self` is
/// `UseDispatch`'s inner provider. That provider is `UseContext` by default, which names no
/// implementation, so the owner becomes what gives the type through the context's wiring: the
/// provider wired for the payload, or under receiver dispatch the payload's own impl of the
/// consumer trait. When neither is found, the result is `None`, and the leaf keeps `UseContext`.
pub fn dispatch_mismatch_owner<'tcx>(
    tcx: TyCtxt<'tcx>,
    mismatch_trait: ty::TraitRef<'tcx>,
    parent: Option<ty::TraitRef<'tcx>>,
) -> Option<DispatchedOwner<'tcx>> {
    dispatch_walk_method(tcx, parent?.def_id)?;
    let owner = tcx.erase_and_anonymize_regions(mismatch_trait.self_ty());
    if !is_provider_trait(tcx, mismatch_trait.def_id) {
        // Another trait's type, such as a payload's `HasErrorType` under receiver dispatch, comes
        // from the enum rather than the first variant.
        return is_auto_dispatch_trait(tcx, mismatch_trait.def_id).then_some(DispatchedOwner {
            owner,
            kind: DispatchMismatchOwner::PayloadImpl,
            trait_did: mismatch_trait.def_id,
        });
    }
    let is_use_context = matches!(
        owner.kind(),
        ty::Adt(def, _) if is_cgp_item(tcx, def.did(), USE_CONTEXT_TYPE, CGP_COMPONENT_CRATE)
    );
    if is_use_context {
        return wired_owner(tcx, mismatch_trait);
    }
    Some(DispatchedOwner {
        owner,
        kind: DispatchMismatchOwner::Provider,
        trait_did: mismatch_trait.def_id,
    })
}

/// What gives a dispatched variant's associated type: the type, whether it is a provider or a
/// payload's impl, and the trait it implements, which the leaf names.
#[derive(Debug, Clone, Copy)]
pub struct DispatchedOwner<'tcx> {
    /// The provider or the payload, e.g. `SummarizePen` or `Pen`.
    pub owner: Ty<'tcx>,
    /// Whether `owner` is a provider or a payload's impl.
    pub kind: DispatchMismatchOwner,
    /// The trait `owner` implements, the provider trait or the consumer trait.
    pub trait_did: DefId,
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
fn wired_owner<'tcx>(
    tcx: TyCtxt<'tcx>,
    start: ty::TraitRef<'tcx>,
) -> Option<DispatchedOwner<'tcx>> {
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
        let has_own_impl = |trait_did| {
            is_local_adt(self_ty)
                && tcx
                    .non_blanket_impls_for_ty(trait_did, self_ty)
                    .next()
                    .is_some()
        };
        if let Some(consumer) = consumer
            && next.def_id() == consumer
            && self_ty == context
            && has_own_impl(consumer)
        {
            return Some(DispatchedOwner {
                owner: self_ty,
                kind: DispatchMismatchOwner::PayloadImpl,
                trait_did: consumer,
            });
        }
        // An aggregate provider reaches the trait only through its delegation blanket, so the
        // walk continues into its own wiring until a type with an impl of its own.
        if next.def_id() == provider_trait && self_ty != context && has_own_impl(provider_trait) {
            return Some(DispatchedOwner {
                owner: self_ty,
                kind: DispatchMismatchOwner::Provider,
                trait_did: provider_trait,
            });
        }
        current = next;
    }
    None
}
