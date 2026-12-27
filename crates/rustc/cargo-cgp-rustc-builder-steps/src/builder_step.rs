//! Recognizing the builder steps that `#[builder]` and `#[cgp_builder]` generate, by their marker
//! supertraits.

use cargo_cgp_facts::{
    BuilderStepMarker, BuilderStepMethodNamer, BuilderStepMethodNamerComponent, BuilderStepReader,
    BuilderStepReaderComponent, HasBuilderStepMarkerType, HasDefIdType, HasTyType,
};
use cargo_cgp_item_names::{
    BUILD_FIELD_TRAIT, CGP_FIELD_CRATE, IS_COMPOSITE_BUILDER_STEP_TRAIT,
    IS_FIELD_BUILDER_STEP_TRAIT, IS_RECORD_BUILDER_STEP_TRAIT, VALUE_ASSOC,
};
use cargo_cgp_rustc_handle::{HasTcx, RustcFactTypes, is_cgp_item};
use cargo_cgp_rustc_solver::{has_instance, projected_type};
use cargo_cgp_rustc_spine::{decode_index, decode_symbol};
use cgp::prelude::*;
use rustc_hir::def::DefKind;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt as _};
use rustc_span::def_id::DefId;

/// The marker of the builder step that `def_id` names, or `None` for any other trait. A builder
/// step's trait has one of `cgp-field`'s three builder-step markers among its supertraits. The
/// marker is found by `DefId` rather than by position. A module step lists its module trait
/// first, and a step with `#[use_type]` lists `HasErrorType` after the marker. A program's own
/// trait with a `BuildField` bound lacks a marker, so it is not a builder step.
///
/// Postcondition: `Some` only when one of `def_id`'s explicit supertraits is one of `cgp-field`'s
/// three markers, the first such supertrait deciding; a `Field` or `Record` holds that marker's
/// argument.
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/recognizers.md` for what
/// counts as a builder step, and `cgp-knowledge-base/cgp/reference/attributes/builder.md` for the
/// markers.
pub fn builder_step_marker(
    tcx: TyCtxt<'_>,
    def_id: DefId,
) -> Option<BuilderStepMarker<RustcFactTypes<'_>>> {
    if !tcx.is_trait(def_id) {
        return None;
    }
    tcx.explicit_super_clauses_of(def_id)
        .skip_binder()
        .iter()
        .filter_map(|(clause, _)| clause.as_trait_clause())
        .find_map(|clause| {
            let trait_ref = clause.skip_binder().trait_ref;
            let marker = |name| is_cgp_item(tcx, trait_ref.def_id, name, CGP_FIELD_CRATE);
            if marker(IS_FIELD_BUILDER_STEP_TRAIT) {
                Some(BuilderStepMarker::<RustcFactTypes<'_>>::Field(
                    trait_ref.args.type_at(1),
                ))
            } else if marker(IS_RECORD_BUILDER_STEP_TRAIT) {
                Some(BuilderStepMarker::<RustcFactTypes<'_>>::Record(
                    trait_ref.args.type_at(1),
                ))
            } else if marker(IS_COMPOSITE_BUILDER_STEP_TRAIT) {
                Some(BuilderStepMarker::<RustcFactTypes<'_>>::Composite)
            } else {
                None
            }
        })
}

/// The method of the builder step that `def_id` names, such as `build_config`, or `None` for a
/// trait without a step's marker or without exactly one method.
pub fn builder_step_method(tcx: TyCtxt<'_>, def_id: DefId) -> Option<String> {
    builder_step_marker(tcx, def_id)?;
    let mut methods = tcx
        .associated_items(def_id)
        .in_definition_order()
        .filter(|item| matches!(item.kind, ty::AssocKind::Fn { .. }));
    let method = methods.next()?;
    methods
        .next()
        .is_none()
        .then(|| tcx.item_name(method.def_id).to_string())
}

/// The methods of the local crate's builder steps that set the field `field` of the struct `target`
/// on a builder, in definition order. A tuple's field goes by its position, such as `0`. A field
/// step sets the field that its marker's tag names, with the type of its impl's `BuildField` value.
/// A record step sets each field of its record, with the field's type there. These steps are left
/// out:
///
/// - **An initializer:** its method lacks a receiver, because it starts a build.
/// - **A composite:** its marker lacks a field's tag or a record.
/// - **A program's own trait:** it lacks a marker.
///
/// Postcondition: every listed method takes `self` and belongs to a local trait with a field or
/// record marker. The type that it gives the field is the field's own, with the lifetimes left out
/// and an associated type taken for the type that it stands for. A step whose type holds a type or
/// constant parameter is listed exactly when some choice of its parameters gives that type, or when
/// the compiler cannot settle whether one does. The bounds on the parameters are not considered.
pub fn builder_steps_setting<'tcx>(
    tcx: TyCtxt<'tcx>,
    target: Ty<'tcx>,
    field: &str,
) -> Vec<String> {
    let Some(field_ty) = struct_field_ty(tcx, target, field) else {
        return Vec::new();
    };
    tcx.hir_crate_items(())
        .definitions()
        .map(|local| local.to_def_id())
        .filter(|&did| matches!(tcx.def_kind(did), DefKind::Trait))
        .filter(|&did| match builder_step_marker(tcx, did) {
            Some(BuilderStepMarker::<RustcFactTypes<'_>>::Field(tag)) => {
                tag_names(tcx, tag, field)
                    && field_step_value(tcx, did)
                        .is_none_or(|(impl_did, value)| may_set(tcx, impl_did, value, field_ty))
            }
            Some(BuilderStepMarker::<RustcFactTypes<'_>>::Record(record)) => {
                struct_field_ty(tcx, record, field)
                    .is_some_and(|record_ty| may_set(tcx, did, record_ty, field_ty))
            }
            Some(BuilderStepMarker::<RustcFactTypes<'_>>::Composite) | None => false,
        })
        .filter(|&did| step_takes_self(tcx, did))
        .filter_map(|did| builder_step_method(tcx, did))
        .collect()
}

/// Whether `tag` is the tag of the field `field`, which is its position for a tuple's field, such
/// as `0`.
fn tag_names(tcx: TyCtxt<'_>, tag: Ty<'_>, field: &str) -> bool {
    decode_symbol(tcx, tag).map_or_else(
        || decode_index(tcx, tag).is_some_and(|index| index.to_string() == field),
        |name| name == field,
    )
}

/// Whether the builder step `step` has a method that takes `self`. An initializer's method does
/// not.
fn step_takes_self(tcx: TyCtxt<'_>, step: DefId) -> bool {
    tcx.associated_items(step)
        .in_definition_order()
        .any(|item| matches!(item.kind, ty::AssocKind::Fn { has_self: true, .. }))
}

/// The type of the field `field` of the struct `ty`, or `None` when `ty` is no struct with it.
fn struct_field_ty<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>, field: &str) -> Option<Ty<'tcx>> {
    let ty::Adt(def, args) = ty.kind() else {
        return None;
    };
    if !def.is_struct() {
        return None;
    }
    let field_def = def
        .non_enum_variant()
        .fields
        .iter()
        .find(|candidate| candidate.name.as_str() == field)?;
    Some(tcx.erase_and_anonymize_regions(field_def.ty(tcx, args).skip_norm_wip()))
}

/// The blanket impl of a field step, and the `Value` that it binds for its `BuildField` bound, over
/// the impl's parameters. `None` when no impl of the step binds one.
fn field_step_value(tcx: TyCtxt<'_>, step: DefId) -> Option<(DefId, Ty<'_>)> {
    tcx.trait_impls_of(step)
        .blanket_impls()
        .iter()
        .find_map(|&impl_did| {
            let mut projections = tcx
                .clauses_of(impl_did)
                .clauses
                .iter()
                .filter_map(|(clause, _)| clause.as_projection_clause())
                .map(|clause| clause.skip_binder());
            let value = projections.find(|projection| {
                let term = projection.projection_term;
                matches!(term.kind, ty::AliasTermKind::ProjectionTy { .. }) && {
                    let assoc = term.expect_projection_def_id();
                    tcx.item_name(assoc).as_str() == VALUE_ASSOC
                        && is_cgp_item(tcx, tcx.parent(assoc), BUILD_FIELD_TRAIT, CGP_FIELD_CRATE)
                }
            })?;
            Some((impl_did, value.term.as_type()?))
        })
}

/// Whether a value of the type `ty`, over the parameters of `definition`, may set a field of the
/// type `field_ty`.
///
/// Postcondition: `true` when some choice of the parameters makes `ty` the field's type, lifetimes
/// apart, or when the compiler cannot settle that.
fn may_set<'tcx>(tcx: TyCtxt<'tcx>, definition: DefId, ty: Ty<'tcx>, field_ty: Ty<'tcx>) -> bool {
    if ty.has_non_region_param() {
        has_instance(tcx, definition, ty, field_ty)
    } else {
        settled_type(tcx, ty) == settled_type(tcx, field_ty)
    }
}

/// The type that `ty` stands for, without its lifetimes, or `ty` itself where the program does not
/// settle an associated type.
fn settled_type<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Ty<'tcx> {
    let ty = tcx.erase_and_anonymize_regions(ty);
    projected_type(tcx, ty).unwrap_or(ty)
}

/// Reads the marker off the trait's supertraits, as [`builder_step_marker`] does.
#[cgp_impl(new ReadMarkerSupertrait)]
#[uses(HasTcx<'tcx>)]
#[use_type(
    HasDefIdType.{DefId = DefId},
    HasTyType.{Ty = Ty<'tcx>},
    HasBuilderStepMarkerType.{open BuilderStepMarker},
)]
impl<'tcx> BuilderStepReader {
    fn builder_step_marker(&self, trait_did: DefId) -> Option<BuilderStepMarker> {
        builder_step_marker(self.tcx(), trait_did)
    }
}

/// Names the one method that the step's trait declares, as [`builder_step_method`] does.
#[cgp_impl(new NameMethodOfStep)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> BuilderStepMethodNamer {
    fn builder_step_method(&self, trait_did: DefId) -> Option<String> {
        builder_step_method(self.tcx(), trait_did)
    }
}
