//! The emitter's wiring: the types of its diagnostics, the providers of what it asks, and its
//! stages in the order they run.

use cgp::prelude::*;
use rustc_errors::DiagInner;
use rustc_errors::emitter::Emitter;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::emitter::{
    ArgumentReaderComponent, AutoDispatchOverlapStage, CgpEmitter, CgpImplMisuseStage,
    CheckAtUnitParametersStage, CheckEntryPreferrerComponent, CompositeStepOutOfOrderStage,
    ConsumerTraitAsKeyStage, CrateFactReaderComponent, DerivedComponentWithoutArgsStage,
    DiagnosticReaderComponent, DiagnosticResolverComponent, DiagnosticTypeProviderComponent,
    DropMacrolessConsequence, DuplicateCheckStage, DuplicateCheckTraitStage, EntryParametersStage,
    FirstTake, GenericDefaultImplStage, GetterReturnsNonCopyStage,
    InnerEmitterTypeProviderComponent, LogFieldNotLogValueStage, LoopKeyStage,
    MessageSearcherComponent, MissingUseProviderStage, OrphanConflictStage,
    ProviderTraitInUsesStage, QuestionMarkCascade, QuestionMarkOnForeignErrorStage, ReadDiagInner,
    RecordRejectedVariant, ReportMacrolessProvider, SpanReaderComponent, SpanTypeProviderComponent,
    StageComponent, UndeclaredRequirementStage, UndeclaredTraitStage, UnimportedAbstractTypeStage,
    UnresolvedWiringOverflowStage, UntypedRaiseStage, WiringConflictStage, WrapForeignErrorStage,
};
use crate::emitter_context::{
    PreferEntryWithObligation, ReadCrateFactsFromTls, ResolveThroughAnchors,
};

delegate_components! {
    <E: Emitter> CgpEmitter<E> {
        InnerEmitterTypeProviderComponent: UseType<E>,
        DiagnosticTypeProviderComponent: UseType<DiagInner>,
        SpanTypeProviderComponent: UseType<Span>,
        [
            DiagnosticReaderComponent,
            MessageSearcherComponent,
            SpanReaderComponent,
            ArgumentReaderComponent,
        ]: ReadDiagInner,
        CrateFactReaderComponent: ReadCrateFactsFromTls,
        CheckEntryPreferrerComponent: PreferEntryWithObligation,
        DiagnosticResolverComponent: ResolveThroughAnchors,
        // The first stage that claims a diagnostic decides it, so the order is behavior.
        StageComponent: FirstTake<Product![
            RecordRejectedVariant,
            CgpImplMisuseStage,
            DerivedComponentWithoutArgsStage,
            ProviderTraitInUsesStage,
            UnresolvedWiringOverflowStage,
            ConsumerTraitAsKeyStage,
            WiringConflictStage,
            OrphanConflictStage,
            AutoDispatchOverlapStage,
            DuplicateCheckStage,
            DuplicateCheckTraitStage,
            CheckAtUnitParametersStage,
            LoopKeyStage,
            GenericDefaultImplStage,
            EntryParametersStage,
            UndeclaredTraitStage,
            CompositeStepOutOfOrderStage,
            MissingUseProviderStage,
            GetterReturnsNonCopyStage,
            ReportMacrolessProvider,
            UnimportedAbstractTypeStage,
            UndeclaredRequirementStage,
            WrapForeignErrorStage,
            QuestionMarkOnForeignErrorStage,
            UntypedRaiseStage,
            LogFieldNotLogValueStage,
            QuestionMarkCascade,
            DropMacrolessConsequence,
        ]>,
    }
}

check_components! {
    <'tcx, E: Emitter> CgpEmitter<E> {
        CrateFactReaderComponent,
        [CheckEntryPreferrerComponent, DiagnosticResolverComponent, StageComponent]: TyCtxt<'tcx>,
    }
}
