//! What the decision on a source error without an error kind asks of the compiler.

use cargo_cgp_errors::{
    FormatChecker, FormatCheckerComponent, FormatTrait, HasRaisedSourceType, RaisedSource,
    RaisedSourceReader, RaisedSourceReaderComponent, RaiserEntryReader, RaiserEntryReaderComponent,
};
use cargo_cgp_facts::{HasDefIdType, HasTraitRefType, HasTyType, HasWiringEntryType, WiringEntry};
use cargo_cgp_item_names::{
    CGP_BASE_TYPES_CRATE, CGP_ERROR_CRATE, ERROR_IMPL_KIND_TRAIT, ERROR_RAISER_COMPONENT,
    ERROR_RAISER_TRAIT,
};
use cargo_cgp_rustc_handle::{HasTcx, is_cgp_item};
use cargo_cgp_rustc_solver::holds;
use cargo_cgp_rustc_wiring_entries::impl_delegate_type;
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, Upcast as _};
use rustc_span::def_id::DefId;
use rustc_span::sym;

/// Recognizes the two traits by their definitions, and reads the arguments of the raiser's.
#[cgp_impl(new ReadRaiserObligation)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasTyType.{Ty = Ty<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasRaisedSourceType.{open RaisedSource},
)]
impl<'tcx> RaisedSourceReader {
    fn raised_source(&self, bound: TraitRef, parent: TraitRef) -> Option<RaisedSource> {
        let tcx = self.tcx();
        let is_kind = is_cgp_item(
            tcx,
            bound.def_id,
            ERROR_IMPL_KIND_TRAIT,
            CGP_BASE_TYPES_CRATE,
        );
        if !is_kind || !is_cgp_item(tcx, parent.def_id, ERROR_RAISER_TRAIT, CGP_ERROR_CRATE) {
            return None;
        }
        Some(RaisedSource {
            source: tcx.erase_and_anonymize_regions(bound.self_ty()),
            raiser: tcx.erase_and_anonymize_regions(parent.self_ty()),
            context: parent.args.types().nth(1)?,
        })
    }
}

/// Asks the trait solver about the standard library's trait.
#[cgp_impl(new AskSolverForFormat)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> FormatChecker {
    fn is_formatted_by(&self, source: Ty, format: FormatTrait) -> bool {
        let tcx = self.tcx();
        let name = match format {
            FormatTrait::Display => sym::Display,
            FormatTrait::Debug => sym::Debug,
        };
        tcx.get_diagnostic_item(name).is_some_and(|trait_did| {
            let bound = ty::TraitRef::new(tcx, trait_did, [source]);
            holds(tcx, ty::Binder::dummy(bound).upcast(tcx))
        })
    }
}

/// Recognizes the key by its definition, and reads the entry's `Delegate`.
#[cgp_impl(new ReadRaiserDelegate)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasWiringEntryType.{open WiringEntry},
)]
impl<'tcx> RaiserEntryReader {
    fn raiser_delegate(&self, entry: &WiringEntry) -> Option<Ty> {
        let tcx = self.tcx();
        let key = entry.key.ty_adt_def()?;
        if !is_cgp_item(tcx, key.did(), ERROR_RAISER_COMPONENT, CGP_ERROR_CRATE) {
            return None;
        }
        impl_delegate_type(tcx, entry.impl_did)
            .map(|delegate| tcx.erase_and_anonymize_regions(delegate))
    }
}
