//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_data::{
    DataBoundReaderComponent, MemberNamerComponent, OnlyMethodNamerComponent,
    OptionalConversionFinderComponent, PartialCounterpartFinderComponent,
    RequiredStateReaderComponent, SimilarVariantFinderComponent,
};
use cargo_cgp_facts::{
    CanResolveProjection as _, DefIdTypeProviderComponent, DeriveCheckerComponent,
    ObligationTypeProviderComponent, ProjectionMismatch, ProjectionResolverComponent,
    TraitRefTypeProviderComponent, TyTypeProviderComponent,
};
use cargo_cgp_rustc_data::{
    CompareVariantNames, DecodeTag, FindToOptional, LookUpCounterpart, ReadDataTraitBound,
    ReadDeclaredKind, ReadRequiredMapper, SearchTraitItems,
};
use cargo_cgp_rustc_handle::RustcFactTypes;
use cargo_cgp_rustc_solver::NormalizeProjection;
use cargo_cgp_rustc_testing::bound_on;
pub use cargo_cgp_rustc_testing::trait_named;
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt};
use rustc_span::def_id::DefId;

/// The compiler handle, as the context that the readers take it from.
#[derive(Clone, Copy, HasField)]
pub struct ReaderCx<'tcx> {
    /// The compiler handle.
    pub tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> ReaderCx<'tcx> {
        TyTypeProviderComponent: UseType<Ty<'tcx>>,
        DefIdTypeProviderComponent: UseType<DefId>,
        TraitRefTypeProviderComponent: UseType<ty::TraitRef<'tcx>>,
        ObligationTypeProviderComponent: UseType<ty::PolyTraitClause<'tcx>>,
        DataBoundReaderComponent: ReadDataTraitBound,
        DeriveCheckerComponent: ReadDeclaredKind,
        MemberNamerComponent: DecodeTag,
        OnlyMethodNamerComponent: SearchTraitItems,
        OptionalConversionFinderComponent: FindToOptional,
        PartialCounterpartFinderComponent: LookUpCounterpart,
        ProjectionResolverComponent: NormalizeProjection,
        RequiredStateReaderComponent: ReadRequiredMapper,
        SimilarVariantFinderComponent: CompareVariantNames,
    }
}

/// Compile `items` with `alias`, the rest of a `pub type` item that is named `Subject`, and run
/// `check` with the compiler's context, the type that the alias stands for, and the alias itself.
pub fn with_subject(
    items: &str,
    alias: &str,
    check: impl for<'tcx> FnOnce(ReaderCx<'tcx>, Ty<'tcx>, DefId) + Send,
) {
    cargo_cgp_rustc_testing::with_subject(items, alias, |tcx, ty, subject| {
        check(ReaderCx { tcx }, ty, subject);
    });
}

/// The trait reference of the trait `name` over `types`, with every lifetime of the trait erased.
/// An associated type among `types` stands for what it resolves to.
pub fn obligation<'tcx>(cx: ReaderCx<'tcx>, name: &str, types: &[Ty<'tcx>]) -> ty::TraitRef<'tcx> {
    let types = types
        .iter()
        .map(|&ty| cx.resolve_projection(ty).unwrap_or(ty));
    bound_on(cx.tcx, name, types)
}

/// The mismatch of the associated type `assoc` of `bound`, which has to be `expected`.
pub fn mismatch<'tcx>(
    cx: ReaderCx<'tcx>,
    bound: ty::TraitRef<'tcx>,
    assoc: &str,
    expected: Ty<'tcx>,
) -> ProjectionMismatch<RustcFactTypes<'tcx>> {
    let assoc_did = cx
        .tcx
        .associated_items(bound.def_id)
        .in_definition_order()
        .find(|item| cx.tcx.item_name(item.def_id).as_str() == assoc)
        .expect("the trait declares the associated type")
        .def_id;
    ProjectionMismatch::<RustcFactTypes<'_>> {
        trait_ref: bound,
        trait_did: bound.def_id,
        owner: bound.self_ty(),
        assoc_did,
        alias: Ty::new_projection(cx.tcx, ty::IsRigid::No, assoc_did, bound.args),
        expected,
    }
}
