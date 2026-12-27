//! The providers of what a stage does with the diagnostics that the emitter's core holds.

use cargo_cgp_buffer::BufEntry;
use cargo_cgp_facts::{HasDefIdType, HasSpanType};
use cargo_cgp_rustc_diag::apply_reshape;
use cargo_cgp_stage::{
    BufferEditor, BufferEditorComponent, EarlyHeaderReader, EarlyHeaderReaderComponent,
    HasDiagnosticType, HasReshapeType, Reshape, UnprovableRequirement, UnprovableRequirementReader,
    UnprovableRequirementReaderComponent,
};
use cgp::prelude::*;
use rustc_errors::DiagInner;
use rustc_span::Span;
use rustc_span::def_id::DefId;

use crate::{EmitterCore, HasEmitterCoreType};

/// Edits the buffer of the core. Each edit holds the buffer's lock for itself alone.
#[cgp_impl(new EditBufferInCore)]
#[use_type(
    HasEmitterCoreType.{open EmitterCore},
    HasDiagnosticType.{Diagnostic = DiagInner},
    HasSpanType.{Span = Span},
    HasReshapeType.{Reshape = Reshape},
)]
impl BufferEditor {
    fn drop_where(
        &mut self,
        #[implicit] emitter_core: &EmitterCore,
        is_sibling: &dyn Fn(&Diagnostic) -> bool,
    ) {
        emitter_core.output().buffer.retain(|entry| match entry {
            BufEntry::Plain(diag) => !is_sibling(diag),
            BufEntry::Pending(pending) => !is_sibling(&pending.diag),
            BufEntry::Resolved(_) => true,
        });
    }

    fn reshape_first(
        &mut self,
        #[implicit] emitter_core: &EmitterCore,
        is_use: &dyn Fn(&Diagnostic) -> bool,
        reshape: Reshape,
    ) -> Option<Span> {
        let mut reshape = Some(reshape);
        let mut reshaped = None;
        emitter_core.output().buffer.retain_mut(|entry| {
            let BufEntry::Plain(diag) = entry else {
                return true;
            };
            if !is_use(diag) {
                return true;
            }
            let Some(Reshape { plan, helps, span }) = reshape.take() else {
                return false;
            };
            reshaped = diag.span.primary_span();
            apply_reshape(diag, plan, helps, span);
            true
        });
        reshaped
    }
}

/// Reads the requirements that the name-resolution pass recorded in the output of the core.
#[cgp_impl(new ReadRequirementsFromCore)]
#[use_type(HasEmitterCoreType.{open EmitterCore})]
impl UnprovableRequirementReader {
    fn unprovable_requirements(
        &self,
        #[implicit] emitter_core: &EmitterCore,
    ) -> Vec<UnprovableRequirement> {
        emitter_core.output().unprovable_requirements.clone()
    }
}

/// Reads the headers that the pass over the elided lifetimes recorded in the output of the core.
#[cgp_impl(new ReadHeadersFromCore)]
#[use_type(HasEmitterCoreType.{open EmitterCore}, HasDefIdType.{DefId = DefId})]
impl EarlyHeaderReader {
    fn early_headers(&self, #[implicit] emitter_core: &EmitterCore) -> Vec<DefId> {
        emitter_core.output().early_headers.clone()
    }
}
