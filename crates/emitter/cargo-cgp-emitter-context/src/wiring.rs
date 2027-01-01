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
    EditBufferInCore, ReadDiagInner, ReadHeadersFromCore, ReadRequirementsFromCore,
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
    ConsumerTraitAsKeyStage, DerivedComponentNameStage, StatementOnOtherKeyStage,
    UnresolvedWiringOverflowStage,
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

// What every context wires alike. A context joins the namespace, and fixes the type of its inner
// emitter itself. It cannot replace an entry that stands here.
cgp_namespace! {
    new CgpEmitterWiring {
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
        // The first stage that claims a diagnostic decides it, so the order is behavior. A stage
        // that has to come before another one says why. No other two are known to claim one
        // diagnostic: their codes, their messages, or what stands at the caret tell them apart. So
        // a new stage can go anywhere after the first entry, unless it takes an error that a
        // present one takes too. It then needs a comment here, and a test in
        // `tests/emitter_context/stage_order.rs`.
        StageComponent: FirstTake<Product![
            // Never claims, and has to see every diagnostic, so nothing may claim one before it.
            RecordRejectedVariant,
            // Drops the errors that follow from a wrong `#[cgp_impl]` header in the same impl. The
            // stages of a generic `#[default_impl]`, of a wrapped foreign error, and of a module
            // type that is not open would report such an error as a mistake of its own.
            CgpImplMisuseStage,
            // Before `ReportMacrolessProvider`. A `#[cgp_provider]` header that derives another
            // struct's name leaves the provider unmarked, as a missing macro does.
            DerivedComponentNameStage,
            ProviderTraitInUsesStage,
            UnresolvedWiringOverflowStage,
            // Before `ConsumerTraitAsKeyStage`, which takes the same `E0782` on a consumer trait
            // and names the full key for it. Also before the stages of the check tables. They take
            // the errors on a key that `delegate_and_check_components!` checks by its place alone.
            StatementOnOtherKeyStage,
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
            // Before `MissingUseProviderStage`, which does not read the type that a call is on. One
            // macro can write a call on the context and one on an inner provider at one place.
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
        ]>,
    }
}
