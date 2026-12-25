//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_facts::{
    ComponentKeyReaderComponent, ComponentParamsReaderComponent, ConsumerTraitFinderComponent,
    DefIdTypeProviderComponent, ItemNamerComponent, ObligationTypeProviderComponent,
    TraitRefTypeProviderComponent, TyRendererComponent, TyTypeProviderComponent,
    WiringEntryListerComponent,
};
use cargo_cgp_providers::{
    AdapterReaderComponent, BlanketDeadEndRecognizerComponent, CoreProviderReaderComponent,
    DispatchLookupRecognizerComponent, ImplMatcherComponent, JudgeEachArgument,
    KeyMatcherComponent, OtherArgumentsFinderComponent, ProvidedTraitFinderComponent,
    ProviderForImplFinderComponent, ProviderRequirementReaderComponent,
    ProviderSlotReaderComponent, SlotCheckerComponent, TraitNamerComponent,
    UnmetLookupReaderComponent, WrittenDelegateReaderComponent,
};
use cargo_cgp_rustc_components::{
    ReadProviderBlanket, ReadProviderGenerics, SearchConsumerBlankets,
};
use cargo_cgp_rustc_handle::NameItemByDefId;
use cargo_cgp_rustc_providers::{
    AskWithProvider, CompareKeyDefinitions, MatchOneArgument, NameTraitOfObligation,
    ReadAdaptingImpls, ReadDelegateBound, ReadIsProviderFor, ReadKnownObligation,
    ReadUnexpandedImpl, RecognizeByDefinition, RecognizeDeadEndByOwnImpl, RecognizeTableInParent,
    SearchEveryTrait, SearchProviderForImpls,
};
use cargo_cgp_rustc_render::RenderTyWithMacros;
pub use cargo_cgp_rustc_testing::trait_named;
use cargo_cgp_rustc_wiring_entries::ListEntriesFromImpls;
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
        AdapterReaderComponent: ReadAdaptingImpls,
        BlanketDeadEndRecognizerComponent: RecognizeDeadEndByOwnImpl,
        ComponentKeyReaderComponent: ReadProviderBlanket,
        ComponentParamsReaderComponent: ReadProviderGenerics,
        ConsumerTraitFinderComponent: SearchConsumerBlankets,
        CoreProviderReaderComponent: RecognizeByDefinition,
        DispatchLookupRecognizerComponent: RecognizeTableInParent,
        ImplMatcherComponent: MatchOneArgument,
        ItemNamerComponent: NameItemByDefId,
        KeyMatcherComponent: CompareKeyDefinitions,
        OtherArgumentsFinderComponent: JudgeEachArgument,
        ProvidedTraitFinderComponent: SearchEveryTrait,
        ProviderForImplFinderComponent: SearchProviderForImpls,
        ProviderRequirementReaderComponent: ReadIsProviderFor,
        ProviderSlotReaderComponent: ReadKnownObligation,
        SlotCheckerComponent: AskWithProvider,
        TyRendererComponent: RenderTyWithMacros,
        WiringEntryListerComponent: ListEntriesFromImpls,
        WrittenDelegateReaderComponent: ReadUnexpandedImpl,
        UnmetLookupReaderComponent: ReadDelegateBound,
        TraitNamerComponent: NameTraitOfObligation,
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
