//! Reading an unmet bound as a lookup in a namespace, as a fact.

use cargo_cgp_facts::{HasTraitRefType, HasTyType};
use cargo_cgp_item_names::{CGP_COMPONENT_CRATE, DELEGATE_COMPONENT_TRAIT};
use cargo_cgp_rustc_components::is_component_marker;
use cargo_cgp_rustc_handle::{HasTcx, is_cgp_item};
use cargo_cgp_rustc_namespaces::is_namespace_lookup_trait;
use cargo_cgp_rustc_spine::is_path_cons;
use cargo_cgp_wiring::{
    HasNamespaceLookupType, NamespaceLookup, NamespaceLookupReader, NamespaceLookupReaderComponent,
};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty};

/// Reads the key and the table off the types of the bound.
#[cgp_impl(new ReadLookupOfBound)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasTyType.{Ty = Ty<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasNamespaceLookupType.{open NamespaceLookup},
)]
impl<'tcx> NamespaceLookupReader {
    fn namespace_lookup(&self, bound: TraitRef) -> Option<NamespaceLookup> {
        let tcx = self.tcx();
        let key = bound.self_ty();
        if !is_namespace_lookup_trait(tcx, bound.def_id)
            || !(is_path_cons(tcx, key) || is_component_marker(tcx, key))
        {
            return None;
        }
        // The arguments start with the key, so there is always a last type.
        let table = bound.args.types().last()?;
        Some(NamespaceLookup {
            key,
            table: tcx.erase_and_anonymize_regions(table),
        })
    }

    fn table_lookup(&self, bound: TraitRef) -> Option<NamespaceLookup> {
        let tcx = self.tcx();
        is_cgp_item(
            tcx,
            bound.def_id,
            DELEGATE_COMPONENT_TRAIT,
            CGP_COMPONENT_CRATE,
        )
        .then(|| NamespaceLookup {
            // `DelegateComponent<Key>`: the arguments are `[Self, Key]`.
            key: bound.args.type_at(1),
            table: tcx.erase_and_anonymize_regions(bound.self_ty()),
        })
    }

    fn is_lookup(&self, bound: TraitRef) -> bool {
        // `DelegateComponent`, the trait of a wiring table, has the form of a namespace too, and
        // comes from CGP's crates.
        is_namespace_lookup_trait(self.tcx(), bound.def_id)
    }
}
