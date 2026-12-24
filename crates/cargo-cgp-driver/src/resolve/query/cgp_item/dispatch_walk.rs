//! Recognizing the variant walk that `#[derive_dispatch]` and `#[cgp_auto_dispatch]` generate.

use cargo_cgp_facts::{
    DispatchStepReader, DispatchStepReaderComponent, DispatchWalkReader,
    DispatchWalkReaderComponent, HasDefIdType, HasTyType,
};
use cargo_cgp_item_names::{
    CGP_FIELD_CRATE, DISPATCH_WALK_PREFIX, EITHER_TYPE, FIELD_TYPE, VOID_TYPE,
};
use cargo_cgp_macro_names::dispatch_walk_name;
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_span::def_id::DefId;

use crate::resolve::query::{HasTcx, decode_symbol, is_cgp_item};

/// The method a dispatch walk dispatches, when `def_id` is one: a trait named
/// `__CgpDispatchWalk__{Trait}__{method}` with an impl for `cgp-field`'s `Either` and one for its
/// `Void`. The impls anchor the recognition to CGP, so a trait that only takes the name is not a
/// walk.
///
/// See `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/recognizers.md` for what
/// counts as a walk, `cgp-knowledge-base/cargo-cgp/implementation/typed-resolution/walk.md` for the
/// descent, and `cgp-knowledge-base/cgp/implementation/asts/dispatch.md` for the walk's names.
pub fn dispatch_walk_method(tcx: TyCtxt<'_>, def_id: DefId) -> Option<String> {
    if !tcx.is_trait(def_id) {
        return None;
    }
    let name = tcx.item_name(def_id);
    let (_, method) = dispatch_walk_name(name.as_str(), DISPATCH_WALK_PREFIX)?;
    let impl_self_is = |type_name: &str| {
        tcx.all_impls(def_id).any(|impl_did| {
            let self_ty = tcx
                .impl_trait_ref(impl_did)
                .instantiate_identity()
                .skip_norm_wip()
                .self_ty();
            let ty::Adt(def, _) = self_ty.kind() else {
                return false;
            };
            is_cgp_item(tcx, def.did(), type_name, CGP_FIELD_CRATE)
        })
    };
    (impl_self_is(EITHER_TYPE) && impl_self_is(VOID_TYPE)).then(|| method.to_owned())
}

/// The variant a dispatch walk's step tries, when `self_ty` is a step's
/// `Either<Field<Tag, Value>, Rest>` and `Tag` is a `Symbol!`.
pub fn dispatch_step_variant<'tcx>(tcx: TyCtxt<'tcx>, self_ty: Ty<'tcx>) -> Option<String> {
    dispatch_step_payload(tcx, self_ty).map(|(variant, _)| variant)
}

/// The variant a dispatch walk's step tries and the payload it holds, when `self_ty` is a step's
/// `Either<Field<Tag, Value>, Rest>` and `Tag` is a `Symbol!`: the tag's name and `Value`, with
/// regions erased.
pub fn dispatch_step_payload<'tcx>(
    tcx: TyCtxt<'tcx>,
    self_ty: Ty<'tcx>,
) -> Option<(String, Ty<'tcx>)> {
    let ty::Adt(either, args) = self_ty.kind() else {
        return None;
    };
    if !is_cgp_item(tcx, either.did(), EITHER_TYPE, CGP_FIELD_CRATE) {
        return None;
    }
    let ty::Adt(field, field_args) = args.type_at(0).kind() else {
        return None;
    };
    if !is_cgp_item(tcx, field.did(), FIELD_TYPE, CGP_FIELD_CRATE) {
        return None;
    }
    let variant = decode_symbol(tcx, field_args.type_at(0))?;
    Some((
        variant,
        tcx.erase_and_anonymize_regions(field_args.type_at(1)),
    ))
}

/// Whether `def_id` is a `#[cgp_auto_dispatch]` trait: one with a blanket impl that bounds a
/// [dispatch walk](dispatch_walk_method), the impl that starts the walk over an enum's variants.
pub fn is_auto_dispatch_trait(tcx: TyCtxt<'_>, def_id: DefId) -> bool {
    tcx.is_trait(def_id)
        && tcx
            .trait_impls_of(def_id)
            .blanket_impls()
            .iter()
            .any(|&impl_did| {
                tcx.clauses_of(impl_did)
                    .instantiate_identity(tcx)
                    .into_iter()
                    .filter_map(|(clause, _)| clause.skip_norm_wip().as_trait_clause())
                    .any(|clause| dispatch_walk_method(tcx, clause.def_id()).is_some())
            })
}

/// Reads the method off the walk's name and checks its impls, as [`dispatch_walk_method`] does.
#[cgp_impl(new ReadWalkName)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasDefIdType.{DefId = DefId})]
impl<'tcx> DispatchWalkReader {
    fn dispatch_walk_method(&self, trait_did: DefId) -> Option<String> {
        dispatch_walk_method(self.tcx(), trait_did)
    }
}

/// Reads the first of the variants that the type lists, as [`dispatch_step_payload`] does.
#[cgp_impl(new ReadFirstVariant)]
#[uses(HasTcx<'tcx>)]
#[use_type(HasTyType.{Ty = Ty<'tcx>})]
impl<'tcx> DispatchStepReader {
    fn dispatch_step_payload(&self, ty: Ty) -> Option<(String, Ty)> {
        dispatch_step_payload(self.tcx(), ty)
    }
}
