//! The stage for a `#[cgp_impl]` header that names the wrong trait.
//!
//! Naming the component's consumer trait, or a non-CGP trait, where the provider trait belongs
//! makes the macro generate an inside-out impl of the wrong trait, which produces a burst of
//! macro-lowering errors (`E0425`, `E0107`, `E0186`, `E0207`, and an `E0308` cascade) plus a
//! downstream check failure, none naming the mistake. The stage recognizes the mistake once from
//! the compiler and reshapes the `E0107` whose caret is on the misused trait name, dropping the
//! rest of the burst.

use cargo_cgp_error_processing::{
    CanPlanClass, CgpImplMisuse, Claim, Leaf, NotAProvider, Resolved,
};
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

use crate::config::CGP_IMPL_CONTEXT_PARAM;
use crate::detect::{self, DetectedCgpImplMisuse};
use crate::emitter::pipeline::{
    CanEditBuffer, CanReadDiagnostic, CanSearchMessages, HasDiagnosticType, HasReshapeType,
    HasSpanType, ReshapeOf, Stage, StageComponent,
};

/// The `#[cgp_impl]` header mistakes found, or `None` until a `TyCtxt` was in scope to look. The
/// macro-lowering errors that trigger detection can arrive before trait solving puts one there, so
/// detection is retried on a later diagnostic; an empty list means none was found. Owned names and
/// `Copy` spans, so the memo outlives the `TyCtxt`.
pub type CgpImplMisuses = Option<Vec<DetectedCgpImplMisuse>>;

/// The crate's `#[cgp_impl]` header mistakes, detected once.
#[cgp_auto_getter]
pub trait HasCgpImplMisuses {
    /// The mistakes.
    fn cgp_impl_misuses(&mut self) -> &mut CgpImplMisuses;
}

/// Reshapes the `E0107` on a misused trait name, and drops the sibling errors of the same mistake:
/// those already buffered as it reshapes, and those that follow as they arrive.
#[cgp_impl(new CgpImplMisuseStage)]
#[uses(
    HasCgpImplMisuses,
    CanReadDiagnostic,
    CanEditBuffer,
    IsCgpImplSibling,
    CanPlanClass<CgpImplMisuse>,
)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span}, HasReshapeType.Reshape)]
impl<'tcx> Stage<TyCtxt<'tcx>> {
    fn run_stage(
        &mut self,
        tcx: Option<TyCtxt<'tcx>>,
        diag: &Diagnostic,
    ) -> Option<Claim<Reshape>> {
        let code = Self::code(diag)?;
        if !matches!(code, 107 | 425 | 186 | 207 | 308) {
            return None;
        }
        // Detection forces HIR and trait-graph queries, which re-enter the `DiagCtxt` lock and
        // abort the compiler if run while an early-phase diagnostic is emitting (name resolution,
        // where the `E0425` lands, is mid-`hir_owner`). So only the `E0107`, a type-lowering-phase
        // error always present for this mistake, triggers it.
        if code == 107 && self.cgp_impl_misuses().is_none() {
            *self.cgp_impl_misuses() = tcx.map(detect::detect_cgp_impl_misuses);
        }
        let misuses = self.cgp_impl_misuses().as_deref()?;
        let primary = Self::primary_span(diag)?;
        if code == 107
            && let Some(misuse) = misuses
                .iter()
                .find(|misuse| misuse.trait_ref_span.overlaps(primary))
        {
            // Keep rustc's caret, already on the misused trait name, without its "expected N
            // generic arguments" label, which no longer fits the reshaped message.
            let (impl_span, macro_span) = (misuse.impl_span, misuse.macro_span);
            // A copy, since the context that plans the reshape holds the mistakes.
            let misuse = misuse.misuse.clone();
            let reshape = self.reshape_of(&misuse);
            // A sibling, notably the name-resolution `E0425`, can arrive before the `E0107`.
            self.drop_where(&|diag| Self::is_cgp_impl_sibling(diag, impl_span, macro_span));
            return Some(Claim::Take(reshape));
        }
        misuses
            .iter()
            .any(|misuse| Self::is_cgp_impl_sibling(diag, misuse.impl_span, misuse.macro_span))
            .then_some(Claim::Drop)
    }
}

/// Whether `resolved` is the downstream check re-report of a detected consumer-trait mistake:
/// every cause a `NotAProvider` leaf naming that mistake's provider struct and the provider trait
/// its header should have targeted. Such a failure is a consequence of the `[CGP-E032]` already
/// shown. A requirement of that impl which fails on its own, such as a field the context lacks,
/// resolves to its own cause through the impl as written, so a report carrying it is kept.
#[cgp_fn]
pub fn restates_cgp_impl_misuse(
    &self,
    #[implicit] cgp_impl_misuses: &CgpImplMisuses,
    resolved: &Resolved,
) -> bool {
    let Some(misuses) = cgp_impl_misuses.as_deref() else {
        return false;
    };
    if misuses.is_empty() || resolved.causes.is_empty() {
        return false;
    }
    resolved.causes.iter().all(|cause| {
        matches!(
            &cause.leaf,
            Leaf::NotAProvider(NotAProvider { provider, provider_trait, .. })
                if misuses.iter().any(|misuse| matches!(
                    &misuse.misuse,
                    CgpImplMisuse::ConsumerTraitInProviderImpl(header)
                        if provider == &misuse.self_ty && provider_trait == &header.provider
                ))
        )
    })
}

/// Whether `diag` is a sibling macro-lowering error of a `#[cgp_impl]` mistake, landing in the impl
/// body (`impl_span`) or at the macro call site the synthesized tokens share (`macro_span`, where
/// the `E0425` and `E0207` sit). `E0425`, `E0186`, and `E0207` are always siblings when they land
/// there; an `E0308` mismatch cascade (from a malformed inner-provider bound) is one only when it
/// mentions the generated `__Context__`, so a type error of the program's own that names no
/// generated type is kept. One that does, in the impl holding the mistake, is dropped with it.
#[cgp_fn]
#[uses(CanReadDiagnostic, CanSearchMessages)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.{Span = Span})]
pub fn is_cgp_impl_sibling(diag: &Diagnostic, impl_span: Span, macro_span: Span) -> bool {
    let Some(primary) = Self::primary_span(diag) else {
        return false;
    };
    if !(impl_span.overlaps(primary) || macro_span.overlaps(primary)) {
        return false;
    }
    match Self::code(diag) {
        Some(425 | 186 | 207) => true,
        Some(308) => Self::has_message(diag, |text| text.contains(CGP_IMPL_CONTEXT_PARAM)),
        _ => false,
    }
}
