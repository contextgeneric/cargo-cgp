//! The emitter's wiring: the types of its diagnostics, and its stages in the order they run.

use cgp::prelude::*;
use rustc_errors::DiagInner;
use rustc_errors::emitter::Emitter;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::emitter::cgp_emitter::CgpEmitter;
use crate::emitter::pipeline::{
    ArgumentReaderComponent, DiagnosticReaderComponent, DiagnosticTypeProviderComponent, FirstTake,
    MessageSearcherComponent, ReadDiagInner, SpanReaderComponent, SpanTypeProviderComponent,
    StageComponent,
};
use crate::emitter::stage::{
    AutoDispatchOverlapStage, CgpImplMisuseStage, CheckAtUnitParametersStage,
    CompositeStepOutOfOrderStage, ConsumerTraitAsKeyStage, DerivedComponentWithoutArgsStage,
    DropMacrolessConsequence, DuplicateCheckStage, DuplicateCheckTraitStage, EntryParametersStage,
    GenericDefaultImplStage, GetterReturnsNonCopyStage, LogFieldNotLogValueStage, LoopKeyStage,
    MissingUseProviderStage, OrphanConflictStage, ProviderTraitInUsesStage, QuestionMarkCascade,
    QuestionMarkOnForeignErrorStage, RecordRejectedVariant, ReportMacrolessProvider,
    UndeclaredRequirementStage, UndeclaredTraitStage, UnimportedAbstractTypeStage,
    UnresolvedWiringOverflowStage, UntypedRaiseStage, WiringConflictStage, WrapForeignErrorStage,
};

delegate_components! {
    <E: Emitter> CgpEmitter<E> {
        DiagnosticTypeProviderComponent: UseType<DiagInner>,
        SpanTypeProviderComponent: UseType<Span>,
        [
            DiagnosticReaderComponent,
            MessageSearcherComponent,
            SpanReaderComponent,
            ArgumentReaderComponent,
        ]: ReadDiagInner,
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
        StageComponent: TyCtxt<'tcx>,
    }
}
