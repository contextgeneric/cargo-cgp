//! Listing the entries of a wiring table: the impls of `DelegateComponent`.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/recognizers.md`.

use cargo_cgp_facts::{
    HasDefIdType, HasTyType, HasWiringEntryType, TableLookupRecognizer,
    TableLookupRecognizerComponent, WiringEntry, WiringEntryLister, WiringEntryListerComponent,
};
use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, DELEGATE_COMPONENT_TRAIT};
use cargo_cgp_rustc_handle::{HasTcx, RustcFactTypes, find_cgp_trait, is_cgp_item};
use cgp::prelude::*;
use rustc_middle::ty::fast_reject::DeepRejectCtxt;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::def_id::DefId;

/// The entries that can be those of `table`, as [`CanListWiringEntries`] describes them. An entry's
/// impl is read when the iterator reaches it.
///
/// [`CanListWiringEntries`]: cargo_cgp_facts::CanListWiringEntries
pub fn wiring_entries<'tcx>(
    tcx: TyCtxt<'tcx>,
    table: Ty<'tcx>,
) -> impl Iterator<Item = WiringEntry<RustcFactTypes<'tcx>>> {
    delegate_component_impls(tcx)
        .map(move |impl_did| wiring_entry(tcx, impl_did))
        .filter(move |entry| may_be_for_type(tcx, entry.table, table))
}

/// Whether an impl that is written for the type `written` can be one for `ty`, where both are a
/// struct, an enum, or a union. A parameter of the impl stands for any type, so an impl for
/// `Store<T>` can be one for `Store<u8>`, and an impl for `Store<u16>` cannot.
///
/// Postcondition: `true` for every impl that is for `ty`. It is also `true` for one that differs
/// from `ty` only in a lifetime, in what an associated type stands for, or in that it takes one
/// type twice, as `Pair<T, T>` does.
pub fn may_be_for_type<'tcx>(tcx: TyCtxt<'tcx>, written: Ty<'tcx>, ty: Ty<'tcx>) -> bool {
    written.ty_adt_def().is_some()
        && ty.ty_adt_def().is_some()
        && DeepRejectCtxt::relate_rigid_infer(tcx).types_may_unify(ty, written)
}

/// The entries that this crate wrote, on any table.
pub fn local_wiring_entries<'tcx>(
    tcx: TyCtxt<'tcx>,
) -> impl Iterator<Item = WiringEntry<RustcFactTypes<'tcx>>> {
    delegate_component_impls(tcx)
        .filter(|impl_did| impl_did.is_local())
        .map(move |impl_did| wiring_entry(tcx, impl_did))
}

/// Every impl of `DelegateComponent`, in the compiler's order.
fn delegate_component_impls(tcx: TyCtxt<'_>) -> impl Iterator<Item = DefId> {
    find_cgp_trait(tcx, DELEGATE_COMPONENT_TRAIT, CGP_COMPONENT_CRATE)
        .into_iter()
        .flat_map(move |trait_did| tcx.all_impls(trait_did))
}

/// The entry that the impl `impl_did` of `DelegateComponent` stands for.
fn wiring_entry(tcx: TyCtxt<'_>, impl_did: DefId) -> WiringEntry<RustcFactTypes<'_>> {
    let trait_ref = tcx
        .impl_trait_ref(impl_did)
        .instantiate_identity()
        .skip_norm_wip();
    WiringEntry::<RustcFactTypes<'_>> {
        impl_did,
        table: trait_ref.self_ty(),
        // `DelegateComponent<Key>`: the arguments are `[Self, Key]`.
        key: trait_ref.args.type_at(1),
    }
}

/// Lists the entries by a scan of the impls of `DelegateComponent`.
#[cgp_impl(new ListEntriesFromImpls)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasWiringEntryType.{open WiringEntry},
)]
impl<'tcx> WiringEntryLister {
    fn wiring_entries(&self, table: Ty) -> Vec<WiringEntry> {
        wiring_entries(self.tcx(), table).collect()
    }

    fn local_wiring_entries(&self) -> Vec<WiringEntry> {
        local_wiring_entries(self.tcx()).collect()
    }
}

/// Recognizes `DelegateComponent` by its definition.
#[cgp_impl(new RecognizeDelegateComponent)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> TableLookupRecognizer {
    fn is_table_lookup(&self, trait_did: DefId) -> bool {
        is_cgp_item(
            self.tcx(),
            trait_did,
            DELEGATE_COMPONENT_TRAIT,
            CGP_COMPONENT_CRATE,
        )
    }
}
