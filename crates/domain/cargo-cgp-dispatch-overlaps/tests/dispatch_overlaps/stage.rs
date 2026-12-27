//! Tests for the stage of an overlap: its gate and what it makes of the decision, over a diagnostic
//! and a fact context of the test's own.

use std::cell::Cell;

use cargo_cgp_claim::Claim;
use cargo_cgp_dispatch_overlaps::{
    AutoDispatchOverlapStage, HelpAutoDispatchOverlap, PlanAutoDispatchOverlap,
};
use cargo_cgp_facts::{HasSpanType, SpanTypeProviderComponent};
use cargo_cgp_plan::{ClassHelperComponent, ClassPlannerComponent, SpanPolicy};
use cargo_cgp_stage::{
    CanRunStage as _, DiagnosticReader, DiagnosticReaderComponent, DiagnosticTypeProviderComponent,
    FactCxBuilder, FactCxBuilderComponent, HasDiagnosticType, MessageSearcher,
    MessageSearcherComponent, SpanReader, SpanReaderComponent, StageComponent,
};
use cgp::prelude::*;

use crate::dispatch_overlaps::overlap_cx::{BLANKET, OverlapCx, written};

/// What the stage reads of a diagnostic: its code, its message, the text of its one note, and the
/// places of its labels, the caret first.
#[derive(Debug, Clone, Copy)]
struct TestDiag {
    code: Option<u32>,
    message: Option<&'static str>,
    note: Option<&'static str>,
    labels: &'static [u32],
}

/// Reads a [`TestDiag`].
struct ReadTestDiag;

#[cgp_impl(ReadTestDiag)]
#[use_type(HasDiagnosticType.{Diagnostic = TestDiag}, HasSpanType.{Span = u32})]
impl DiagnosticReader {
    fn code(diag: &Diagnostic) -> Option<u32> {
        diag.code
    }

    fn main_message(diag: &Diagnostic) -> Option<&str> {
        diag.message
    }

    fn primary_span(diag: &Diagnostic) -> Option<Span> {
        diag.labels.first().copied()
    }
}

#[cgp_impl(ReadTestDiag)]
#[use_type(HasDiagnosticType.{Diagnostic = TestDiag})]
impl MessageSearcher {
    fn has_message(diag: &Diagnostic, accepts: &dyn Fn(&str) -> bool) -> bool {
        diag.message.into_iter().chain(diag.note).any(accepts)
    }

    fn has_text(diag: &Diagnostic, accepts: &dyn Fn(&str) -> bool) -> bool {
        diag.message.into_iter().chain(diag.note).any(accepts)
    }
}

#[cgp_impl(ReadTestDiag)]
#[use_type(HasDiagnosticType.{Diagnostic = TestDiag}, HasSpanType.{Span = u32})]
impl SpanReader {
    fn labelled_spans(diag: &Diagnostic) -> Vec<Span> {
        diag.labels.to_vec()
    }

    fn primary_spans(diag: &Diagnostic) -> Vec<Span> {
        diag.labels.iter().take(1).copied().collect()
    }

    fn secondary_span(diag: &Diagnostic) -> Option<Span> {
        diag.labels.get(1).copied()
    }

    fn all_spans(diag: &Diagnostic) -> Vec<Span> {
        diag.labels.to_vec()
    }
}

/// A context that runs the stage over one program, and counts the fact contexts that it builds.
#[derive(HasField)]
struct TestEmitter {
    program: OverlapCx,
    built: Cell<usize>,
}

/// Gives the program of the emitter, over a handle that stands for the compiler's.
#[cgp_impl(new CountOverlapCx)]
impl<'a> FactCxBuilder<'a, ()> for TestEmitter {
    type FactCx = OverlapCx;

    fn fact_cx(&'a self, _handle: ()) -> OverlapCx {
        self.built.set(self.built.get() + 1);
        self.program.clone()
    }
}

delegate_components! {
    TestEmitter {
        DiagnosticTypeProviderComponent: UseType<TestDiag>,
        SpanTypeProviderComponent: UseType<u32>,
        [
            DiagnosticReaderComponent,
            MessageSearcherComponent,
            SpanReaderComponent,
        ]: ReadTestDiag,
        FactCxBuilderComponent: CountOverlapCx,
        StageComponent: AutoDispatchOverlapStage,
        ClassPlannerComponent: PlanAutoDispatchOverlap,
        ClassHelperComponent: HelpAutoDispatchOverlap,
    }
}

/// An emitter over the macro's impl and one of the program for `self_ty`.
fn emitter(self_ty: &'static str) -> TestEmitter {
    TestEmitter {
        program: OverlapCx {
            impls: vec![BLANKET, written(self_ty)],
        },
        built: Cell::new(0),
    }
}

/// The conflict of the two impls of [`emitter`].
const CONFLICT: TestDiag = TestDiag {
    code: Some(119),
    message: Some("conflicting implementations of trait `HasArea` for type `String`"),
    note: None,
    labels: &[10, 20],
};

// Property: the conflict of the two impls is reshaped with rustc's carets kept, and one that the
//   decision leaves is left.
// Relies on: the decision's tests in `auto_dispatch_overlap_decision.rs`.
#[test]
fn an_overlap_is_reshaped_at_both_impls() {
    let claim = emitter("std::String").run_stage(Some(()), &CONFLICT);
    let Some(Claim::Take(reshape)) = claim else {
        panic!("the stage takes the conflict");
    };
    assert_eq!(
        reshape.plan.header,
        "[CGP-E023] `#[cgp_auto_dispatch]` implements `HasArea` for every extensible type, so the \
         impl for `printed String` overlaps it"
    );
    assert_eq!(reshape.span, SpanPolicy::Keep);
    assert!(emitter("T").run_stage(Some(()), &CONFLICT).is_none());
}

// Property: for an associated type, the header names the type of the message, and a note on another
//   crate's impls decides on the reason.
#[test]
fn an_associated_type_is_read_off_the_messages() {
    let mut open = CONFLICT;
    open.note = Some(
        "upstream crates may add a new impl of trait `HasFields` for type `String` in future \
         versions",
    );
    for (diag, note) in [
        (
            CONFLICT,
            "`String` is an extensible type, so the macro already implements `HasArea` for it by \
             calling each variant's payload",
        ),
        (open, "another crate may make `String` an extensible type"),
    ] {
        let claim = emitter("<App as HasNameType>::Name").run_stage(Some(()), &diag);
        let Some(Claim::Take(reshape)) = claim else {
            panic!("the stage takes the conflict");
        };
        assert!(reshape.plan.header.contains("the impl for `String`"));
        assert_eq!(reshape.plan.notes, [note]);
    }
}

// Property: a diagnostic of another code, or one without the compiler's handle, is left, and no
//   fact is asked about it.
// Concern: the search for the impls goes through every impl of the crate.
// Handled: the stage builds the fact context after its gate.
#[test]
fn an_error_outside_the_gate_asks_no_fact() {
    let mut code = CONFLICT;
    code.code = Some(277);
    let mut no_code = CONFLICT;
    no_code.code = None;
    for (handle, diag) in [(None, CONFLICT), (Some(()), code), (Some(()), no_code)] {
        let mut emitter = emitter("std::String");
        assert!(emitter.run_stage(handle, &diag).is_none(), "{diag:?}");
        assert_eq!(emitter.built.get(), 0, "{diag:?}");
    }
}
