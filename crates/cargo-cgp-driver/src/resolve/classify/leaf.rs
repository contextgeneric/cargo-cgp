//! Turning a terminal predicate into the rustc-free [`Leaf`] the emitter words.

use std::marker::PhantomData;

use cargo_cgp_bounds::{CanNameAssocTypeMismatch as _, CanNameOrdinaryBound as _};
use cargo_cgp_data::{CanNameDataCause as _, CanNameUnknownField as _, CanNameUnsetRead as _};
use cargo_cgp_dispatch::CanNamePayloadCause as _;
use cargo_cgp_facts::{CanReadFieldBound as _, ProjectionMismatch};
use cargo_cgp_fields::{CanNameCopiedFieldMismatch as _, CanNameFieldCause as _};
use cargo_cgp_leaf::Leaf;
use cargo_cgp_providers::{CanNameUnmetLookup as _, CanReadUnmetLookup as _};
use cargo_cgp_wiring::CanDecideNamespaceLookup as _;
use cgp::core::field::impls::CanUpcast as _;
use rustc_middle::ty::{self, Ty};

use crate::resolve::classify::{error_kind_under_raiser, source_without_error_kind_leaf};
use crate::resolve::ctx::RustcCx;
use crate::resolve::query::RustcFactTypes;

/// Classify the terminal predicate a dependency chain bottoms out on, or `None` when it is a
/// `DelegateComponent` routing dead-end rather than a root cause ([`delegate_leaf_shape`]). The
/// walk never hands it an unmet `CanUseComponent` or `IsProviderFor`, which it drops as plumbing
/// before descending. A requirement on extensible data becomes its [`data_cause`], or a
/// [`Leaf::Field`] for the update of a field that the struct lacks. A `HasField` whose tag spells a
/// name becomes the [`field_cause`], a [`Leaf::FieldTypeMismatch`] when its branch carried an unmet
/// projection (`mismatch` is `Some`) and otherwise a [`Leaf::Field`], or a [`Leaf::FieldsNotSet`]
/// on a builder that does not hold the field; one whose tag spells none, such as an `Index`, goes
/// on as any other bound, with an unmet projection too; an owned `#[implicit]` read's `ValueGetter`
/// projection is a [`Leaf::FieldTypeMismatch`] as well ([`copied_field_type_mismatch`]); a branch
/// whose unmet projection is on the associated type of any *other* trait becomes a
/// [`Leaf::AssocTypeMismatch`]; an unmet `DelegateComponent<Marker>`, a component the context does
/// not wire, becomes a [`Leaf::MissingWiring`] naming that component marker (or, for a redirect
/// path, a [`Leaf::MissingRedirectWiring`] on the context and a [`Leaf::MissingDispatchEntry`] on
/// an aggregate provider); an unmet namespace lookup (`Path: DefaultNamespace<Table>` or a user
/// `cgp_namespace!` trait), a `RedirectLookup` whose path the table does not terminate, becomes a
/// [`Leaf::MissingRedirectWiring`] naming the path when the table is the context, and a
/// [`Leaf::MissingDispatchEntry`] when it is an aggregate provider; a `#[cgp_auto_dispatch]` walk's
/// bound on a variant's payload becomes the [`payload_cause`], and a raiser's bound on the kind of
/// its source a [`Leaf::SourceWithoutErrorKind`]; any other bound becomes a
/// [`Leaf::Bound`] restating it as `self: Trait` ([`ordinary_bound`]).
///
/// [`copied_field_type_mismatch`]:
///     cargo_cgp_fields::CanNameCopiedFieldMismatch::copied_field_type_mismatch
/// [`data_cause`]: cargo_cgp_data::CanNameDataCause::data_cause
/// [`delegate_leaf_shape`]: cargo_cgp_providers::CanDecideDelegateLeaf::delegate_leaf_shape
/// [`field_cause`]: cargo_cgp_fields::CanNameFieldCause::field_cause
/// [`ordinary_bound`]: cargo_cgp_bounds::CanNameOrdinaryBound::ordinary_bound
/// [`payload_cause`]: cargo_cgp_dispatch::CanNamePayloadCause::payload_cause
pub fn classify_leaf<'tcx>(
    cx: RustcCx<'_, 'tcx>,
    leaf_ref: ty::TraitRef<'tcx>,
    context: Ty<'tcx>,
    parent: Option<ty::TraitRef<'tcx>>,
    mismatch: Option<ProjectionMismatch<RustcFactTypes<'tcx>>>,
) -> Option<Leaf> {
    let tcx = cx.tcx;
    // An extensible-data operation's bound names the field or variant whose state its partial value
    // records, read off the presence markers before the generic shapes below claim it. An update of
    // a field that the struct lacks is the field's cause.
    if mismatch.is_none()
        && let Some(field) = cx.unknown_field_update(leaf_ref)
    {
        return Some(Leaf::Field(field));
    }
    if let Some(leaf) = cx.data_cause(leaf_ref, parent, mismatch.as_ref()) {
        return Some(leaf.upcast(PhantomData::<Leaf>));
    }
    // An owned `#[implicit]` read of a field of another type fails on its getter's `Value`. That
    // projection names the field, as a `HasField` projection does.
    if let Some(mismatch) = mismatch
        && let Some(cause) = cx.copied_field_type_mismatch(&mismatch)
    {
        return Some(Leaf::FieldTypeMismatch(cause));
    }
    // A projection mismatch on a trait that is *not* `HasField`, most often a CGP abstract type the
    // context binds one way and a provider pins another. Classified before the trait-keyed branches
    // below, since the leaf is about the projected type rather than the trait bound (which holds).
    if let Some(mismatch) = mismatch
        && cx.field_bound(leaf_ref).is_none()
    {
        return cx
            .assoc_type_mismatch(&mismatch, context, parent)
            .map(Leaf::AssocTypeMismatch);
    }
    if let Some(lookup) = cx.unmet_lookup(leaf_ref, context, parent) {
        return cx.unmet_lookup_cause(&lookup);
    }
    if let Some(leaf) = cx.unmet_namespace_lookup(leaf_ref, context) {
        return Some(leaf.upcast(PhantomData::<Leaf>));
    }
    // A field that a builder does not hold is not set yet, although the struct declares it.
    if mismatch.is_none()
        && let Some(cause) = cx.unset_field_read(leaf_ref)
    {
        return Some(Leaf::FieldsNotSet(cause));
    }
    if let Some(leaf) = cx.field_cause(leaf_ref, parent, mismatch.as_ref()) {
        return Some(leaf.upcast(PhantomData::<Leaf>));
    }
    // Two bounds that look like ordinary ones have a cause of their own, by the obligation above.
    if let Some(leaf) = cx.payload_cause(leaf_ref, context, parent) {
        return Some(leaf.upcast(PhantomData::<Leaf>));
    }
    if error_kind_under_raiser(tcx, leaf_ref, parent)
        && let Some(leaf) = source_without_error_kind_leaf(tcx, leaf_ref, parent?)
    {
        return Some(leaf);
    }
    Some(Leaf::Bound(cx.ordinary_bound(leaf_ref, parent)))
}
