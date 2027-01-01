//! Reading the type a requirement gives a field, from the impl that requires it.

use cargo_cgp_facts::{HasDefIdType, HasTraitRefType, HasTyType};
use cargo_cgp_fields::{
    HasRequiredAssocTypeType, RequiredAssocType, RequiredAssocTypeReader,
    RequiredAssocTypeReaderComponent, RequiredFieldTypeReader, RequiredFieldTypeReaderComponent,
};
use cargo_cgp_rustc_handle::HasTcx;
use cargo_cgp_rustc_misdirected_impls::misdirected_impl_clauses;
use cargo_cgp_rustc_solver::{match_impl, matched_impl};
use cgp::prelude::*;
use rustc_infer::infer::TyCtxtInferExt;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt, TypingMode};
use rustc_span::def_id::DefId;
use rustc_trait_selection::traits::ObligationCtxt;

/// The type the impl satisfying `parent` requires `leaf` (a `HasField` bound) to project, read off
/// the associated-type constraint beside the bound (the `f64` of
/// `HasField<Symbol!("height"), Value = f64>`, as a getter or an `#[implicit]` argument writes it).
/// A provider whose impl names the consumer trait in its header has no impl satisfying `parent`, so
/// that impl's own clauses are read instead ([`misdirected_impl_clauses`]). `None` when no impl
/// matches `parent`, no constraint names `leaf`, or the type it names is not concrete, so a fix
/// never names a type the program could not write.
pub fn required_field_type<'tcx>(
    tcx: TyCtxt<'tcx>,
    parent: ty::TraitRef<'tcx>,
    leaf: ty::TraitRef<'tcx>,
) -> Option<Ty<'tcx>> {
    let required = written_constraint(tcx, parent, leaf)?;
    let is_open = required.has_param() || required.has_placeholders() || required.has_aliases();
    (!is_open).then_some(required)
}

/// The type of the associated-type constraint that the impl satisfying `parent` has beside its
/// bound `leaf`, as the impl writes it for the types of `parent`. It is found as
/// [`required_field_type`] says, and is `None` where a type in the constraint is not settled by
/// `parent`.
fn written_constraint<'tcx>(
    tcx: TyCtxt<'tcx>,
    parent: ty::TraitRef<'tcx>,
    leaf: ty::TraitRef<'tcx>,
) -> Option<Ty<'tcx>> {
    if parent.has_escaping_bound_vars() || leaf.has_escaping_bound_vars() {
        return None;
    }
    let leaf = tcx.erase_and_anonymize_regions(leaf);
    if let Some(clauses) = misdirected_impl_clauses(tcx, parent) {
        return required_type_in(tcx, clauses, leaf);
    }
    // `parent` carries no bound variables (checked above), so its binder is a dummy.
    let parent = ty::Binder::dummy(parent);
    let impl_did = matched_impl(tcx, parent)?;
    let infcx = tcx.infer_ctxt().build(TypingMode::non_body_analysis());
    let ocx = ObligationCtxt::new(&infcx);
    let impl_args = match_impl(&ocx, parent, impl_did)?;
    let clauses = tcx
        .clauses_of(impl_did)
        .instantiate(tcx, impl_args)
        .into_iter()
        .map(|(clause, _)| infcx.deeply_resolve_ignoring_regions(clause.skip_norm_wip()));
    required_type_in(tcx, clauses, leaf)
}

/// Matches the impl and reads its clauses, as [`required_field_type`] does.
#[cgp_impl(new ReadConstraintOfImpl)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>}, HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>})]
impl<'tcx> RequiredFieldTypeReader {
    fn required_field_type(&self, parent: TraitRef, bound: TraitRef) -> Option<Ty> {
        required_field_type(self.tcx(), parent, bound)
    }
}

/// Matches the impl and reads its clauses, as [`required_field_type`] does, and takes the type
/// apart where it is an associated type.
#[cgp_impl(new ReadAssocConstraintOfImpl)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasTraitRefType.{TraitRef = ty::TraitRef<'tcx>},
    HasRequiredAssocTypeType.{open RequiredAssocType},
)]
impl<'tcx> RequiredAssocTypeReader {
    fn required_assoc_type(&self, parent: TraitRef, read: TraitRef) -> Option<RequiredAssocType> {
        let tcx = self.tcx();
        let required = written_constraint(tcx, parent, read)?;
        let ty::Alias(_, alias) = required.kind() else {
            return None;
        };
        let ty::AliasTyKind::Projection { def_id } = alias.kind else {
            return None;
        };
        let of = alias.trait_ref(tcx);
        Some(RequiredAssocType {
            owner: of.self_ty(),
            trait_did: of.def_id,
            assoc: def_id,
            params: of.args.types().skip(1).collect(),
        })
    }
}

/// The type the constraint among an impl's instantiated `clauses` requires the region-erased `leaf`
/// to project.
fn required_type_in<'tcx>(
    tcx: TyCtxt<'tcx>,
    clauses: impl IntoIterator<Item = ty::Clause<'tcx>>,
    leaf: ty::TraitRef<'tcx>,
) -> Option<Ty<'tcx>> {
    for clause in clauses {
        if clause.has_non_region_infer() {
            continue;
        }
        let Some(projection) = tcx
            .erase_and_anonymize_regions(clause)
            .as_projection_clause()
        else {
            continue;
        };
        let projection = projection.skip_binder();
        if !matches!(
            projection.projection_term.kind,
            ty::AliasTermKind::ProjectionTy { .. }
        ) || projection.projection_term.trait_ref(tcx) != leaf
        {
            continue;
        }
        return projection.term.as_type();
    }
    None
}
