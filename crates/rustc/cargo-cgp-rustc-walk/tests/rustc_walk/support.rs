//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_facts::{
    BoundPartsReaderComponent, CanResolveProjection as _, ComponentKeyReaderComponent,
    DataTraitRecognizerComponent, DefIdTypeProviderComponent, DispatchWalkReaderComponent,
    HoldsCheckerComponent, ImplObligationReaderComponent, ObligationTypeProviderComponent,
    ProjectionResolverComponent, ProviderContextReaderComponent, TraitRefReaderComponent,
    TraitRefTypeProviderComponent, TyTypeProviderComponent,
};
use cargo_cgp_rustc_components::ReadProviderBlanket;
use cargo_cgp_rustc_data_traits::RecognizeByFieldCrates;
use cargo_cgp_rustc_dispatch_walks::ReadWalkName;
use cargo_cgp_rustc_handle::{ReadBoundParts, ReadContextArgument};
use cargo_cgp_rustc_solver::{
    AskSolver, MatchImplHeader, NormalizeProjection, SkipObligationBinder,
};
use cargo_cgp_rustc_testing::bound_on;
pub use cargo_cgp_rustc_testing::trait_named;
use cargo_cgp_rustc_walk::{
    CompareParts, CountParts, EraseRegions, FindErrorType, FindPlaceholder, HashNode,
    HashObligation, NodeKey, ReadAdtHead, RecognizeCheckTraits, RecognizeDelegateComponent,
    RecognizeHasField, TrimUnknownTail,
};
use cargo_cgp_walk::{
    FieldAccessRecognizerComponent, FingerprintTypeProviderComponent, LifetimeEraserComponent,
    NodeKeyBuilderComponent, NodeKeyTypeProviderComponent, ObligationComparerComponent,
    ObligationFingerprinterComponent, ObligationMeasurerComponent, OpenLookupTrimmerComponent,
    OpenTypeRecognizerComponent, ProviderCheckRecognizerComponent, TableLookupRecognizerComponent,
    TypeErrorRecognizerComponent, TypeHeadReaderComponent,
};
use cgp::prelude::*;
use rustc_data_structures::fingerprint::Fingerprint;
use rustc_middle::ty::{self, Ty, TyCtxt, Upcast as _};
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
        FingerprintTypeProviderComponent: UseType<Fingerprint>,
        NodeKeyTypeProviderComponent: UseType<NodeKey>,
        BoundPartsReaderComponent: ReadBoundParts,
        ComponentKeyReaderComponent: ReadProviderBlanket,
        DataTraitRecognizerComponent: RecognizeByFieldCrates,
        DispatchWalkReaderComponent: ReadWalkName,
        FieldAccessRecognizerComponent: RecognizeHasField,
        HoldsCheckerComponent: AskSolver,
        ImplObligationReaderComponent: MatchImplHeader,
        LifetimeEraserComponent: EraseRegions,
        NodeKeyBuilderComponent: HashNode,
        ObligationFingerprinterComponent: HashObligation,
        OpenLookupTrimmerComponent: TrimUnknownTail,
        OpenTypeRecognizerComponent: FindPlaceholder,
        ProjectionResolverComponent: NormalizeProjection,
        ProviderCheckRecognizerComponent: RecognizeCheckTraits,
        ProviderContextReaderComponent: ReadContextArgument,
        TableLookupRecognizerComponent: RecognizeDelegateComponent,
        TraitRefReaderComponent: SkipObligationBinder,
        TypeErrorRecognizerComponent: FindErrorType,
        TypeHeadReaderComponent: ReadAdtHead,
        ObligationMeasurerComponent: CountParts,
        ObligationComparerComponent: CompareParts,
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

/// The obligation that the first of `types` implements the trait `name` for the others.
pub fn clause<'tcx>(
    cx: ReaderCx<'tcx>,
    name: &str,
    types: &[Ty<'tcx>],
) -> ty::PolyTraitClause<'tcx> {
    ty::Binder::dummy(obligation(cx, name, types)).upcast(cx.tcx)
}

/// A type that a call leaves open, as the walk carries it.
pub fn unknown(tcx: TyCtxt<'_>) -> Ty<'_> {
    let bound = ty::PlaceholderType::new_anon(ty::UniverseIndex::ROOT, ty::BoundVar::from_u32(0));
    Ty::new_placeholder(tcx, bound)
}
