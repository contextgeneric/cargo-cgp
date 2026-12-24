//! Listing the entries of a wiring table: the impls of `DelegateComponent`.
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/recognizers.md`.

use std::marker::PhantomData;

use cargo_cgp_facts::{
    DefIdTypeProviderComponent, HasDefIdType, HasTyType, HasWiringEntryType,
    TyTypeProviderComponent, WiringEntry, WiringEntryLister, WiringEntryListerComponent,
};
use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, DELEGATE_COMPONENT_TRAIT};
use cgp::prelude::*;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::def_id::DefId;

use crate::resolve::query::{HasTcx, find_cgp_trait};

/// The compiler's types that an entry holds, for a reader that has the handle alone. Its
/// [`WiringEntry`] is the type that the compiler's context has.
pub struct RustcEntryTypes<'tcx>(PhantomData<TyCtxt<'tcx>>);

delegate_components! {
    <'tcx> RustcEntryTypes<'tcx> {
        DefIdTypeProviderComponent: UseType<DefId>,
        TyTypeProviderComponent: UseType<Ty<'tcx>>,
    }
}

/// The entries on the struct or enum of `table`, as [`CanListWiringEntries`] describes them. An
/// entry's impl is read when the iterator reaches it.
///
/// [`CanListWiringEntries`]: cargo_cgp_facts::CanListWiringEntries
pub fn wiring_entries<'tcx>(
    tcx: TyCtxt<'tcx>,
    table: Ty<'tcx>,
) -> impl Iterator<Item = WiringEntry<RustcEntryTypes<'tcx>>> {
    let table_did = table.ty_adt_def().map(|def| def.did());
    delegate_component_impls(tcx)
        .map(move |impl_did| wiring_entry(tcx, impl_did))
        .filter(move |entry| {
            table_did.is_some() && entry.table.ty_adt_def().map(|def| def.did()) == table_did
        })
}

/// The entries that this crate wrote, on any table.
pub fn local_wiring_entries<'tcx>(
    tcx: TyCtxt<'tcx>,
) -> impl Iterator<Item = WiringEntry<RustcEntryTypes<'tcx>>> {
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
fn wiring_entry(tcx: TyCtxt<'_>, impl_did: DefId) -> WiringEntry<RustcEntryTypes<'_>> {
    let trait_ref = tcx
        .impl_trait_ref(impl_did)
        .instantiate_identity()
        .skip_norm_wip();
    WiringEntry::<RustcEntryTypes<'_>> {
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
