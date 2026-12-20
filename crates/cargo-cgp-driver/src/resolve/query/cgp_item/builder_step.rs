//! Recognizing the builder steps that `#[builder]` and `#[cgp_builder]` generate, by their marker
//! supertraits.

use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::def_id::DefId;

use crate::config::{
    CGP_FIELD_CRATE, IS_COMPOSITE_BUILDER_STEP_TRAIT, IS_FIELD_BUILDER_STEP_TRAIT,
    IS_RECORD_BUILDER_STEP_TRAIT,
};
use crate::resolve::query::is_cgp_item;

/// The marker a builder step's trait carries, with what the step builds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuilderStepMarker<'tcx> {
    /// A field step's `IsFieldBuilderStep<Tag>`, with the field's tag.
    Field(Ty<'tcx>),
    /// A record step's `IsRecordBuilderStep<Record>`, with the record it inserts.
    Record(Ty<'tcx>),
    /// A composite's `IsCompositeBuilderStep`, which does not name a field.
    Composite,
}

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
/// See `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/anchors.md` for the anchors
/// that classify a step's call, and `cgp-knowledge-base/cgp/reference/attributes/builder.md` for
/// the markers.
pub fn builder_step_marker(tcx: TyCtxt<'_>, def_id: DefId) -> Option<BuilderStepMarker<'_>> {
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
                Some(BuilderStepMarker::Field(trait_ref.args.type_at(1)))
            } else if marker(IS_RECORD_BUILDER_STEP_TRAIT) {
                Some(BuilderStepMarker::Record(trait_ref.args.type_at(1)))
            } else if marker(IS_COMPOSITE_BUILDER_STEP_TRAIT) {
                Some(BuilderStepMarker::Composite)
            } else {
                None
            }
        })
}
