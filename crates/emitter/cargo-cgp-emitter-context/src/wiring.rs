//! The wiring that the contexts share: the types of their diagnostics, the providers of what the
//! emitter asks, and the stages in the order they run.

use cargo_cgp_body_mistakes::{
    LogFieldNotLogValueStage, QuestionMarkOnForeignErrorStage, UntypedRaiseStage,
    WrapForeignErrorStage,
};
use cargo_cgp_builder_mistakes::CompositeStepOutOfOrderStage;
use cargo_cgp_cause::{
    CauseDescriberComponent, CauseGrouperComponent, CauseHelperComponent, CauseReconcilerComponent,
    FixClearerComponent, LeafTypeProviderComponent, UnimplementedProviderRecognizerComponent,
};
use cargo_cgp_check_tables::{
    CheckAtUnitParametersStage, CheckMacroReaderComponent, CheckOfNonComponentStage,
    DuplicateCheckStage, DuplicateCheckTraitStage,
};
use cargo_cgp_claim::FirstTake;
use cargo_cgp_diagnosis_plan::FailureClassWorderComponent;
use cargo_cgp_dispatch_overlaps::AutoDispatchOverlapStage;
use cargo_cgp_emitter::{
    CheckEntryPreferrerComponent, CrateFactReaderComponent, DiagnosticResolverComponent,
    EditBufferInCore, QuestionMarkCascade, ReadDiagInner, ReadHeadersFromCore,
    ReadRequirementsFromCore,
};
use cargo_cgp_entry_generics::{EntryParametersStage, GenericDefaultImplStage, LoopKeyStage};
use cargo_cgp_facts::{
    ByteRangeReaderComponent, DefIdTypeProviderComponent, SpanTypeProviderComponent,
};
use cargo_cgp_getters::GetterReturnsNonCopyStage;
use cargo_cgp_leaf::Leaf;
use cargo_cgp_module_types::{ModuleTypeNotOpenStage, ModuleTypeWithoutContextStage};
use cargo_cgp_plan::{ClassHelperComponent, ClassPlannerComponent};
use cargo_cgp_postprocess::MessageCxBuilderComponent;
use cargo_cgp_rejected_derives::RecordRejectedVariant;
use cargo_cgp_rustc_check_tables::ReadCheckMacroOfExpansion;
use cargo_cgp_rustc_handle::ReadRangeOfSpan;
use cargo_cgp_rustc_resolver::ResolveThroughAnchors;
use cargo_cgp_stage::{
    ArgumentReaderComponent, BufferEditorComponent, DiagnosticReaderComponent,
    DiagnosticTypeProviderComponent, EarlyHeaderReaderComponent, FactCxBuilderComponent,
    MessageSearcherComponent, NoteReaderComponent, SpanReaderComponent, StageComponent,
    UnprovableRequirementReaderComponent,
};
use cargo_cgp_trait_misuse::{
    CgpImplMisuseStage, ProviderTraitInUsesStage, ReportMacrolessProvider,
};
use cargo_cgp_undeclared_requirements::{
    IllFormedTypeStage, UndeclaredRequirementStage, UnimportedAbstractTypeStage,
};
use cargo_cgp_undeclared_traits::{MissingUseProviderStage, UndeclaredTraitStage};
use cargo_cgp_wiring_conflicts::{OrphanConflictStage, WiringConflictStage};
use cargo_cgp_wiring_names::{
    ConsumerTraitAsKeyStage, DerivedComponentNameStage, UnresolvedWiringOverflowStage,
};
use cargo_cgp_wording_wiring::SharedWordings;
use cgp::prelude::*;
use rustc_errors::DiagInner;
use rustc_span::Span;
use rustc_span::def_id::DefId;

use crate::BuildMessageCx;
use crate::check_entry::PreferEntryWithObligation;
use crate::crate_facts::ReadCrateFactsFromTls;
use crate::fact_cx::BuildRustcCx;

/// What every context wires alike. A context delegates each component here, and fixes the type of
/// its inner emitter itself.
pub struct SharedEmitterComponents;

delegate_components! {
    SharedEmitterComponents {
        DiagnosticTypeProviderComponent: UseType<DiagInner>,
        SpanTypeProviderComponent: UseType<Span>,
        DefIdTypeProviderComponent: UseType<DefId>,
        [
            DiagnosticReaderComponent,
            MessageSearcherComponent,
            NoteReaderComponent,
            SpanReaderComponent,
            ArgumentReaderComponent,
        ]: ReadDiagInner,
        ByteRangeReaderComponent: ReadRangeOfSpan,
        BufferEditorComponent: EditBufferInCore,
        UnprovableRequirementReaderComponent: ReadRequirementsFromCore,
        EarlyHeaderReaderComponent: ReadHeadersFromCore,
        CrateFactReaderComponent: ReadCrateFactsFromTls,
        CheckMacroReaderComponent: ReadCheckMacroOfExpansion,
        MessageCxBuilderComponent: BuildMessageCx,
        FactCxBuilderComponent: BuildRustcCx,
        CheckEntryPreferrerComponent: PreferEntryWithObligation,
        DiagnosticResolverComponent: ResolveThroughAnchors,
        LeafTypeProviderComponent: UseType<Leaf>,
        [
            CauseDescriberComponent,
            CauseGrouperComponent,
            CauseHelperComponent,
            CauseReconcilerComponent,
            ClassHelperComponent,
            ClassPlannerComponent,
            FailureClassWorderComponent,
            FixClearerComponent,
            UnimplementedProviderRecognizerComponent,
        ]: SharedWordings,
        // The first stage that claims a diagnostic decides it, so the order is behavior.
        StageComponent: FirstTake<Product![
            RecordRejectedVariant,
            CgpImplMisuseStage,
            DerivedComponentNameStage,
            ProviderTraitInUsesStage,
            UnresolvedWiringOverflowStage,
            ConsumerTraitAsKeyStage,
            WiringConflictStage,
            OrphanConflictStage,
            AutoDispatchOverlapStage,
            DuplicateCheckStage,
            DuplicateCheckTraitStage,
            CheckAtUnitParametersStage,
            CheckOfNonComponentStage,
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
            IllFormedTypeStage,
            WrapForeignErrorStage,
            QuestionMarkOnForeignErrorStage,
            UntypedRaiseStage,
            LogFieldNotLogValueStage,
            ModuleTypeNotOpenStage,
            ModuleTypeWithoutContextStage,
            QuestionMarkCascade,
        ]>,
    }
}
