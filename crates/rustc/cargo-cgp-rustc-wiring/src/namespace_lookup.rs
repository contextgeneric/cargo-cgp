//! Reading an unmet bound as a lookup in a namespace, as a fact.

use cargo_cgp_facts::{HasTraitRefType, HasTyType};
use cargo_cgp_rustc_components::is_component_marker;
use cargo_cgp_rustc_handle::HasTcx;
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

    fn is_lookup(&self, bound: TraitRef) -> bool {
        // `DelegateComponent`, the trait of a wiring table, has the form of a namespace too, and
        // comes from CGP's crates.
        is_namespace_lookup_trait(self.tcx(), bound.def_id)
    }
}
