//! Reading an unmet `DelegateComponent`, and the shapes that tell one on a delegation table from a
//! routing dead-end.

use cargo_cgp_facts::{HasDefIdType, HasTraitRefType, HasTyType};
use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, DELEGATE_COMPONENT_TRAIT};
use cargo_cgp_providers::{
    BlanketDeadEndRecognizer, BlanketDeadEndRecognizerComponent, DispatchLookupRecognizer,
    DispatchLookupRecognizerComponent, HasUnmetLookupType, TraitNamer, TraitNamerComponent,
    UnmetLookup, UnmetLookupReader, UnmetLookupReaderComponent,
};
use cargo_cgp_rustc_handle::{HasTcx, is_cgp_item};
use cargo_cgp_rustc_impls::owner_has_impl_of;
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_span::def_id::DefId;

/// Reads the table and the key off a bound on `DelegateComponent`.
#[cgp_impl(new ReadDelegateBound)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasUnmetLookupType.{open UnmetLookup},
)]
impl<'tcx> UnmetLookupReader {
    fn unmet_lookup(
        &self,
        bound: TraitRef,
        context: Ty,
        parent: Option<TraitRef>,
    ) -> Option<UnmetLookup> {
        let tcx = self.tcx();
        is_cgp_item(
            tcx,
            bound.def_id,
            DELEGATE_COMPONENT_TRAIT,
            CGP_COMPONENT_CRATE,
        )
        .then(|| UnmetLookup {
            lookup_trait: bound.def_id,
            owner: tcx.erase_and_anonymize_regions(bound.self_ty()),
            // `DelegateComponent<Key>`: the arguments are `[Self, Key]`.
            key: bound.args.type_at(1),
            context,
            parent,
        })
    }
}

/// Asks the compiler for the name of the obligation's trait.
#[cgp_impl(new NameTraitOfObligation)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>})]
impl<'tcx> TraitNamer {
    fn trait_name(&self, obligation: TraitRef) -> String {
        self.tcx().item_name(obligation.def_id).to_string()
    }
}

/// Compares the parent's type with the owner, and looks for the owner's impl, as
/// [`is_blanket_dead_end`] does.
#[cgp_impl(new RecognizeDeadEndByOwnImpl)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>}, HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>})]
impl<'tcx> BlanketDeadEndRecognizer {
    fn is_blanket_dead_end(&self, owner: Ty, parent: TraitRef) -> bool {
        is_blanket_dead_end(self.tcx(), owner, parent)
    }
}

/// Looks for the owner among the parts of the parent's type, as [`is_dispatch_lookup`] does.
#[cgp_impl(new RecognizeTableInParent)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>}, HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>})]
impl<'tcx> DispatchLookupRecognizer {
    fn is_dispatch_lookup(&self, owner: Ty, parent: TraitRef) -> bool {
        is_dispatch_lookup(self.tcx(), owner, parent.self_ty())
    }
}

/// Whether an unmet `DelegateComponent` on `owner` was reached through the delegation blanket of
/// `parent`, an obligation on `owner` itself, although `owner` has a concrete impl of `parent`'s
/// trait: the blanket was tried only because that impl did not unify.
///
/// Precondition: the lifetimes of `owner` are erased.
pub fn is_blanket_dead_end<'tcx>(
    tcx: TyCtxt<'tcx>,
    owner: Ty<'tcx>,
    parent: ty::TraitRef<'tcx>,
) -> bool {
    tcx.erase_and_anonymize_regions(parent.self_ty()) == owner
        && owner_has_impl_of(tcx, parent.def_id, owner)
}

/// Whether an unmet `DelegateComponent` on `owner` is a **dispatch lookup into a separate table**:
/// `owner` is a *proper subterm* of `parent_self`, the `Self` of the provider impl whose
/// `where`-clause introduced the lookup. This is the shape every dispatcher provider shares:
/// `UseDelegate<Components>` / `UseInputDelegate<Components>` and any custom dispatcher hold their
/// table as a parameter and look a key up in it (`Components: DelegateComponent<Key>`), so the
/// lookup's owner is *inside* the provider's `Self`, never equal to it. The generic delegation
/// blanket, by contrast, keys on the provider *itself* (`P: DelegateComponent<Marker>` with
/// `Self = P`), where owner equals `parent_self`, so this returns `false` for it, leaving the
/// blanket cases to the context and owner-property checks. Recognizing the lookup structurally
/// means an entry-less table is still reported, where the owner-property heuristic (which needs a
/// wired key to find) would miss it.
///
/// Precondition: the lifetimes of `owner` are erased.
pub fn is_dispatch_lookup<'tcx>(tcx: TyCtxt<'tcx>, owner: Ty<'tcx>, parent_self: Ty<'tcx>) -> bool {
    let parent_self = tcx.erase_and_anonymize_regions(parent_self);
    parent_self != owner
        && parent_self
            .walk()
            .filter_map(|arg| arg.as_type())
            .any(|sub| tcx.erase_and_anonymize_regions(sub) == owner)
}
