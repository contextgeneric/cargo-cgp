//! The context for human-readable output.

use std::ops::{Deref, DerefMut};
use std::sync::Arc;

use cargo_cgp_cause::{
    CauseDescriberComponent, CauseGrouperComponent, CauseHelperComponent, CauseReconcilerComponent,
    FixClearerComponent, LeafTypeProviderComponent, UnimplementedProviderRecognizerComponent,
};
use cargo_cgp_check_tables::CheckMacroReaderComponent;
use cargo_cgp_diagnosis_plan::FailureClassWorderComponent;
use cargo_cgp_emitter::{
    CanFlush, CheckEntryPreferrerComponent, CrateFactReaderComponent, DiagnosticResolverComponent,
    EmitterCore, InnerEmitterTypeProviderComponent,
};
use cargo_cgp_facts::{
    ByteRangeReaderComponent, DefIdTypeProviderComponent, SpanTypeProviderComponent,
};
use cargo_cgp_leaf::{Leaf, ResolvedClass};
use cargo_cgp_plan::{ClassHelperComponent, ClassPlannerComponent};
use cargo_cgp_postprocess::MessageCxBuilderComponent;
use cargo_cgp_stage::{
    ArgumentReaderComponent, BufferEditorComponent, DiagnosticReaderComponent,
    DiagnosticTypeProviderComponent, EarlyHeaderReaderComponent, FactCxBuilderComponent,
    MessageSearcherComponent, NoteReaderComponent, SpanReaderComponent, StageComponent,
    UnprovableRequirementReaderComponent,
};
use cgp::core::field::types::Life;
use cgp::prelude::*;
use rustc_errors::annotate_snippet_emitter_writer::AnnotateSnippetEmitter;
use rustc_middle::ty::TyCtxt;
use rustc_span::source_map::SourceMap;

use crate::SharedEmitterComponents;
use crate::memory::EmitterMemory;

/// Transforms CGP diagnostics before handing them to the compiler's emitter for human-readable
/// output. The session holds it through [`DeferringEmitter`](cargo_cgp_emitter::DeferringEmitter),
/// which decides when a diagnostic is transformed.
#[derive(HasField)]
pub struct HumanCgpEmitter {
    /// What the tails and the flush own.
    emitter_core: EmitterCore<Self>,
    /// What the resolver and the stages remember, whose fields count as this context's own.
    memory: EmitterMemory,
}

impl HumanCgpEmitter {
    /// Wrap `inner`, which renders against `source_map`. A note on a panic in the emitter names
    /// `bug_report_url`.
    pub fn new(
        inner: AnnotateSnippetEmitter,
        source_map: Option<Arc<SourceMap>>,
        bug_report_url: &'static str,
    ) -> Self {
        Self {
            emitter_core: EmitterCore::<Self>::new(inner, source_map, bug_report_url),
            memory: EmitterMemory::default(),
        }
    }
}

impl Deref for HumanCgpEmitter {
    type Target = EmitterMemory;

    fn deref(&self) -> &EmitterMemory {
        &self.memory
    }
}

impl DerefMut for HumanCgpEmitter {
    fn deref_mut(&mut self) -> &mut EmitterMemory {
        &mut self.memory
    }
}

impl Drop for HumanCgpEmitter {
    /// Flush the buffered diagnostics when the compiler drops the emitter, the one place with every
    /// diagnostic in hand.
    fn drop(&mut self) {
        self.flush_diagnostics();
    }
}

delegate_components! {
    HumanCgpEmitter {
        InnerEmitterTypeProviderComponent: UseType<AnnotateSnippetEmitter>,
        [
            DiagnosticTypeProviderComponent,
            SpanTypeProviderComponent,
            DefIdTypeProviderComponent,
            DiagnosticReaderComponent,
            MessageSearcherComponent,
            NoteReaderComponent,
            SpanReaderComponent,
            ArgumentReaderComponent,
            ByteRangeReaderComponent,
            BufferEditorComponent,
            UnprovableRequirementReaderComponent,
            EarlyHeaderReaderComponent,
            CrateFactReaderComponent,
            CheckMacroReaderComponent,
            MessageCxBuilderComponent,
            FactCxBuilderComponent,
            CheckEntryPreferrerComponent,
            DiagnosticResolverComponent,
            StageComponent,
            LeafTypeProviderComponent,
            CauseDescriberComponent,
            CauseGrouperComponent,
            CauseHelperComponent,
            CauseReconcilerComponent,
            ClassHelperComponent,
            ClassPlannerComponent,
            FailureClassWorderComponent,
            FixClearerComponent,
            UnimplementedProviderRecognizerComponent,
        ]: SharedEmitterComponents,
    }
}

check_components! {
    <'a, 'tcx> HumanCgpEmitter {
        [
            ByteRangeReaderComponent,
            BufferEditorComponent,
            UnprovableRequirementReaderComponent,
            EarlyHeaderReaderComponent,
            CrateFactReaderComponent,
            CheckMacroReaderComponent,
        ],
        MessageCxBuilderComponent: Life<'a>,
        FactCxBuilderComponent: (Life<'a>, TyCtxt<'tcx>),
        [CheckEntryPreferrerComponent, DiagnosticResolverComponent, StageComponent]: TyCtxt<'tcx>,
        [
            CauseDescriberComponent,
            CauseGrouperComponent,
            CauseHelperComponent,
            CauseReconcilerComponent,
            FixClearerComponent,
            UnimplementedProviderRecognizerComponent,
        ]: Leaf,
        FailureClassWorderComponent: ResolvedClass,
    }
}
