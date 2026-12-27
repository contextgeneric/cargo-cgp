//! The stage for a `#[cgp_impl]` header that names the wrong trait.
//!
//! Naming the component's consumer trait, or a non-CGP trait, where the provider trait belongs
//! makes the macro generate an inside-out impl of the wrong trait, which produces a burst of
//! macro-lowering errors (`E0425`, `E0107`, `E0186`, `E0207`, and an `E0308` cascade) plus a
//! downstream check failure, none naming the mistake. The stage recognizes the mistake once from
//! the compiler and reshapes the `E0107` whose caret is on the misused trait name, dropping the
//! rest of the burst.

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_claim::Claim;
use cargo_cgp_facts::CanReadByteRange;
use cargo_cgp_item_names::CGP_IMPL_CONTEXT_PARAM;
use cargo_cgp_plan::{CanHelpClass, CanPlanClass};
use cargo_cgp_stage::{
    CanEditBuffer, CanReadDiagnostic, CanSearchMessages, HasDiagnosticType, HasFactCx,
    HasReshapeType, ReshapeClass, Stage, StageComponent,
};
use cgp::prelude::*;

use crate::{CgpImplMisuse, DetectCgpImplMisuses, DetectedCgpImplMisuse};

/// The `#[cgp_impl]` header mistakes found, or `None` until a compiler handle was in scope to look.
/// The macro-lowering errors that trigger detection can arrive before trait solving puts one there,
/// so detection is retried on a later diagnostic; an empty list means none was found. The names and
/// the byte ranges are the memory's own, so it outlives the handle.
pub type CgpImplMisuses = Option<Vec<DetectedCgpImplMisuse>>;

/// The crate's `#[cgp_impl]` header mistakes, detected once.
#[cgp_auto_getter]
pub trait HasCgpImplMisuses {
    /// The mistakes.
    fn cgp_impl_misuses(&mut self) -> &mut CgpImplMisuses;
}

/// Reshapes the `E0107` on a misused trait name, and drops the sibling errors of the same mistake:
/// those already buffered as it reshapes, and those that follow as they arrive.
///
/// The stage looks for the mistakes before any diagnostic of the analysis's queue is transformed.
/// A check that fails for the wrong header alone can come before the `E0107` there, and it is then
/// known as a consequence ([`IsMisdirectedImpl`]).
#[cgp_impl(new CgpImplMisuseStage)]
#[uses(
    HasCgpImplMisuses,
    DetectMisusesOnce<Handle>,
    CanReadDiagnostic,
    CanReadByteRange,
    CanEditBuffer,
    IsCgpImplSibling,
    CanHelpClass<CgpImplMisuse>,
    CanPlanClass<CgpImplMisuse>,
)]
#[use_type(HasDiagnosticType.Diagnostic, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle> {
    fn collect_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) {
        self.detect_misuses_once(handle, diag);
    }

    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        let code = Self::code(diag)?;
        if !matches!(code, 107 | 425 | 186 | 207 | 308) {
            return None;
        }
        self.detect_misuses_once(handle, diag);
        let misuses = self.cgp_impl_misuses().as_deref()?;
        let caret = Self::byte_range(Self::primary_span(diag)?);
        if code == 107
            && let Some(misuse) = misuses
                .iter()
                .find(|misuse| misuse.trait_name.overlaps(caret))
        {
            let (impl_block, macro_call) = (misuse.impl_block, misuse.macro_call);
            // A copy, since the context that plans the reshape holds the mistakes.
            let misuse = misuse.misuse.clone();
            let reshape = self.reshape_class(&misuse);
            // A sibling, notably the name-resolution `E0425`, can arrive before the `E0107`.
            self.drop_where(&|diag| Self::is_cgp_impl_sibling(diag, impl_block, macro_call));
            return Some(Claim::Take(reshape));
        }
        misuses
            .iter()
            .any(|misuse| Self::is_cgp_impl_sibling(diag, misuse.impl_block, misuse.macro_call))
            .then_some(Claim::Drop)
    }
}

/// Look for the crate's mistakes when `diag` is an `E0107`, unless an earlier look had a handle.
///
/// Detection forces HIR and trait-graph queries, which re-enter the `DiagCtxt` lock and abort the
/// compiler if run while an early-phase diagnostic is emitting (name resolution, where the `E0425`
/// lands, is mid-`hir_owner`). So only the `E0107`, a type-lowering-phase error always present for
/// this mistake, triggers it.
#[cgp_fn]
#[uses(HasCgpImplMisuses, CanReadDiagnostic)]
#[use_type(HasDiagnosticType.Diagnostic)]
pub fn detect_misuses_once<Handle>(&mut self, handle: Option<Handle>, diag: &Diagnostic)
where
    Self: for<'a> HasFactCx<'a, Handle, FactCx: DetectCgpImplMisuses>,
{
    if Self::code(diag) == Some(107) && self.cgp_impl_misuses().is_none() {
        let found = handle.map(|handle| self.fact_cx(handle).detect_cgp_impl_misuses());
        *self.cgp_impl_misuses() = found;
    }
}

/// Whether a detected mistake is that the header of the impl at `impl_block` names a consumer
/// trait. Before the detection, there is none.
#[cgp_fn]
pub fn is_misdirected_impl(
    &self,
    #[implicit] cgp_impl_misuses: &CgpImplMisuses,
    impl_block: ByteRange,
) -> bool {
    cgp_impl_misuses.iter().flatten().any(|misuse| {
        matches!(misuse.misuse, CgpImplMisuse::ConsumerTraitInProviderImpl(_))
            && misuse.impl_block == impl_block
    })
}

/// Whether `diag` is a sibling macro-lowering error of a `#[cgp_impl]` mistake, landing in the impl
/// body (`impl_block`) or at the macro call site the synthesized tokens share (`macro_call`, where
/// the `E0425` and `E0207` sit). `E0425`, `E0186`, and `E0207` are always siblings when they land
/// there; an `E0308` mismatch cascade (from a malformed inner-provider bound) is one only when it
/// mentions the generated `__Context__`, so a type error of the program's own that names no
/// generated type is kept. One that does, in the impl holding the mistake, is dropped with it.
#[cgp_fn]
#[uses(CanReadDiagnostic, CanReadByteRange, CanSearchMessages)]
#[use_type(HasDiagnosticType.Diagnostic)]
pub fn is_cgp_impl_sibling(
    diag: &Diagnostic,
    impl_block: ByteRange,
    macro_call: ByteRange,
) -> bool {
    let Some(caret) = Self::primary_span(diag) else {
        return false;
    };
    let caret = Self::byte_range(caret);
    if !(impl_block.overlaps(caret) || macro_call.overlaps(caret)) {
        return false;
    }
    match Self::code(diag) {
        Some(425 | 186 | 207) => true,
        Some(308) => Self::has_message(diag, &|text| text.contains(CGP_IMPL_CONTEXT_PARAM)),
        _ => false,
    }
}
