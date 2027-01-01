//! What the decision on a source error without an error kind asks of the compiler.

use cargo_cgp_errors::{
    FormatChecker, FormatCheckerComponent, FormatTrait, HasRaiserType, Raiser, RaiserEntryReader,
    RaiserEntryReaderComponent, RaiserReader, RaiserReaderComponent, TypeWithoutErrorFinder,
    TypeWithoutErrorFinderComponent, TypeWithoutKindFinder, TypeWithoutKindFinderComponent,
};
use cargo_cgp_facts::{HasDefIdType, HasTraitRefType, HasTyType, HasWiringEntryType, WiringEntry};
use cargo_cgp_item_names::{
    CGP_BASE_TYPES_CRATE, CGP_ERROR_CRATE, ERROR_IMPL_KIND_TRAIT, ERROR_RAISER_COMPONENT,
    ERROR_RAISER_TRAIT,
};
use cargo_cgp_rustc_handle::{HasTcx, find_cgp_trait, is_cgp_item, trait_ref_outside_binder};
use cargo_cgp_rustc_solver::{holds, impl_where_obligations};
use cargo_cgp_rustc_wiring_entries::impl_delegate_type;
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, Upcast as _};
use rustc_span::def_id::DefId;
use rustc_span::{Symbol, sym};

/// Recognizes the trait by its definition.
#[cgp_impl(new ReadKindBound)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>}, HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>})]
impl<'tcx> TypeWithoutKindFinder {
    fn type_without_kind(&self, bound: TraitRef) -> Option<Ty> {
        let tcx = self.tcx();
        is_cgp_item(
            tcx,
            bound.def_id,
            ERROR_IMPL_KIND_TRAIT,
            CGP_BASE_TYPES_CRATE,
        )
        .then(|| tcx.erase_and_anonymize_regions(bound.self_ty()))
    }
}

/// Follows the bounds of the impl that the solver matches for each type.
#[cgp_impl(new FollowErrorImpls)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> TypeWithoutErrorFinder {
    fn type_without_error(&self, source: Ty) -> Option<Ty> {
        let tcx = self.tcx();
        let error = tcx.get_diagnostic_item(Symbol::intern("Error"))?;
        let sized = tcx.lang_items().sized_trait();
        let kind = find_cgp_trait(tcx, ERROR_IMPL_KIND_TRAIT, CGP_BASE_TYPES_CRATE)?;
        let asks =
            |ty, trait_did| ty::Binder::dummy(ty::TraitRef::new(tcx, trait_did, [ty])).upcast(tcx);
        let mut found = source;
        // An impl can require the trait of a larger type than its own, so the steps are counted.
        for _ in 0..MAX_ERROR_IMPLS {
            let required = impl_where_obligations(tcx, asks(found, error)).unwrap_or_default();
            let unmet: Vec<_> = required
                .into_iter()
                .filter(|required| Some(required.def_id()) != sized && !holds(tcx, *required))
                .collect();
            match unmet[..] {
                [] => return (!holds(tcx, asks(found, kind))).then_some(found),
                [inner] if inner.def_id() == error => {
                    let inner = trait_ref_outside_binder(tcx, inner).self_ty();
                    found = tcx.erase_and_anonymize_regions(inner);
                }
                _ => return None,
            }
        }
        None
    }
}

/// How many impls [`FollowErrorImpls`] goes through, which no type that a person writes comes near.
const MAX_ERROR_IMPLS: usize = 32;

/// Recognizes the trait by its definition, and reads its arguments.
#[cgp_impl(new ReadRaiserObligation)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasTyType.{Ty = Ty<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasRaiserType.{open Raiser},
)]
impl<'tcx> RaiserReader {
    fn raiser_of(&self, obligation: TraitRef) -> Option<Raiser> {
        let tcx = self.tcx();
        if !is_cgp_item(tcx, obligation.def_id, ERROR_RAISER_TRAIT, CGP_ERROR_CRATE) {
            return None;
        }
        Some(Raiser {
            provider: tcx.erase_and_anonymize_regions(obligation.self_ty()),
            context: obligation.args.types().nth(1)?,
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
