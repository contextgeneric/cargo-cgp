//! Tests for the two stages: their gates and what they make of the decisions, over a diagnostic and
//! a fact context of the test's own.

use std::cell::Cell;

use cargo_cgp_claim::{Claim, FirstTake};
use cargo_cgp_facts::{HasSpanType, SpanTypeProviderComponent};
use cargo_cgp_module_types::{
    AliasUse, HelpModuleTypeNotOpen, HelpModuleTypeWithoutContext, ModuleAlias, ModuleTypeNotOpen,
    ModuleTypeNotOpenStage, ModuleTypeWithoutContext, ModuleTypeWithoutContextStage,
    PlanModuleTypeNotOpen, PlanModuleTypeWithoutContext,
};
use cargo_cgp_plan::{ClassHelperComponent, ClassPlannerComponent, SpanPolicy};
use cargo_cgp_stage::{
    CanRunStage as _, DiagnosticReader, DiagnosticReaderComponent, DiagnosticTypeProviderComponent,
    FactCxBuilder, FactCxBuilderComponent, HasDiagnosticType, MessageSearcher,
    MessageSearcherComponent, NoteReader, NoteReaderComponent, StageComponent,
};
use cgp::prelude::*;

use crate::module_types::program_cx::{ProgramCx, contexts, shapes_and_tags};

/// What the stages read of a diagnostic.
#[derive(Debug, Clone, Copy)]
struct TestDiag {
    code: Option<u32>,
    label: &'static str,
    note: &'static str,
    caret: Option<&'static str>,
}

/// Reads a [`TestDiag`].
struct ReadTestDiag;

#[cgp_impl(ReadTestDiag)]
#[use_type(HasDiagnosticType.{Diagnostic = TestDiag}, HasSpanType.{Span = &'static str})]
impl DiagnosticReader {
    fn code(diag: &Diagnostic) -> Option<u32> {
        diag.code
    }

    fn main_message(_diag: &Diagnostic) -> Option<&str> {
        None
    }

    fn primary_span(diag: &Diagnostic) -> Option<Span> {
        diag.caret
    }
}

#[cgp_impl(ReadTestDiag)]
#[use_type(HasDiagnosticType.{Diagnostic = TestDiag})]
impl MessageSearcher {
    fn has_message(diag: &Diagnostic, accepts: &dyn Fn(&str) -> bool) -> bool {
        accepts(diag.note)
    }

    fn has_text(diag: &Diagnostic, accepts: &dyn Fn(&str) -> bool) -> bool {
        accepts(diag.label) || accepts(diag.note)
    }
}

#[cgp_impl(ReadTestDiag)]
#[use_type(HasDiagnosticType.{Diagnostic = TestDiag})]
impl NoteReader {
    fn notes(diag: &Diagnostic) -> Vec<String> {
        vec!["method defined here".to_owned(), diag.note.to_owned()]
    }
}

/// A context that runs the stages over one program, and counts the fact contexts that it builds.
#[derive(HasField)]
struct TestEmitter {
    program: ProgramCx,
    built: Cell<usize>,
}

/// Gives the program of the emitter, over a handle that stands for the compiler's.
#[cgp_impl(new CountProgramCx)]
impl<'a> FactCxBuilder<'a, ()> for TestEmitter {
    type FactCx = ProgramCx;

    fn fact_cx(&'a self, _handle: ()) -> ProgramCx {
        self.built.set(self.built.get() + 1);
        self.program.clone()
    }
}

delegate_components! {
    TestEmitter {
        open { ClassHelperComponent, ClassPlannerComponent };

        DiagnosticTypeProviderComponent: UseType<TestDiag>,
        SpanTypeProviderComponent: UseType<&'static str>,
        [DiagnosticReaderComponent, MessageSearcherComponent, NoteReaderComponent]: ReadTestDiag,
        FactCxBuilderComponent: CountProgramCx,
        StageComponent: FirstTake<Product![ModuleTypeNotOpenStage, ModuleTypeWithoutContextStage]>,
        @ClassPlannerComponent.ModuleTypeNotOpen: PlanModuleTypeNotOpen,
        @ClassHelperComponent.ModuleTypeNotOpen: HelpModuleTypeNotOpen,
        @ClassPlannerComponent.ModuleTypeWithoutContext: PlanModuleTypeWithoutContext,
        @ClassHelperComponent.ModuleTypeWithoutContext: HelpModuleTypeWithoutContext,
    }
}

/// The place that names the alias of `Slot`.
const SLOT: &str = "Slot in the body";

/// An emitter over a program with a module of shapes, and one path to the alias of `Slot`.
fn emitter() -> TestEmitter {
    let slot = ModuleAlias {
        name: "Slot".to_owned(),
        params_after_context: 0,
    };
    let used = AliasUse::<ProgramCx> {
        alias: "Slot",
        written: "Slot".to_owned(),
        impl_did: None,
        contexts_around: vec!["App".to_owned()],
        macro_call: None,
    };
    TestEmitter {
        program: ProgramCx {
            definition_contexts: contexts(Some("__Context__"), &[]),
            module_types: shapes_and_tags(),
            aliases: vec![("Slot", slot)],
            uses: vec![(SLOT, used)],
        },
        built: Cell::new(0),
    }
}

/// The error on a `Label` that is not open.
const NOT_OPEN: TestDiag = TestDiag {
    code: Some(308),
    label: "expected associated type, found `__Label<_>`",
    note: "expected associated type `<__Context__ as shapes::HasShapeTypes>::Label`\n              \
           found enum `shapes::__Label<<__Context__ as HasName>::Name>`",
    caret: Some("shape.label"),
};

/// The error on a `Slot` without its context.
const WITHOUT_CONTEXT: TestDiag = TestDiag {
    code: Some(284),
    label: "cannot infer type for type parameter `Context` declared on the type alias `Slot`",
    note: "cannot satisfy `<_ as HasUnit>::Unit == _`",
    caret: Some(SLOT),
};

// Property: each error is reshaped at its caret, with its own code.
// Relies on: the decisions' tests in `not_open_decision.rs` and `without_context_decision.rs`.
#[test]
fn each_mistake_is_reshaped() {
    for (diag, header) in [
        (
            NOT_OPEN,
            "[CGP-E073] the module type `Label` of `HasShapeTypes` is not open here",
        ),
        (
            WITHOUT_CONTEXT,
            "[CGP-E074] the context of the module type `Slot` cannot be inferred",
        ),
    ] {
        let Some(Claim::Take(reshape)) = emitter().run_stage(Some(()), &diag) else {
            panic!("a stage takes {diag:?}");
        };
        assert_eq!(reshape.plan.header, header);
        assert_eq!(reshape.span, SpanPolicy::Primary);
    }
}

// Property: a diagnostic without the code, the text, a caret, or a handle is left, and no fact is
//   asked about it.
// Concern: every ordinary mismatch is an `E0308`, and the types of the modules are listed from
//   every trait of every crate.
// Handled: the stage builds the fact context only for a note with an associated type.
#[test]
fn a_failure_outside_the_gates_asks_no_fact() {
    let mut ordinary = NOT_OPEN;
    ordinary.note = "expected `u8`\n   found `u16`";
    let mut no_types = NOT_OPEN;
    no_types.note = "arguments to this method are incorrect";
    let mut other_code = NOT_OPEN;
    other_code.code = Some(271);
    let mut no_code = NOT_OPEN;
    no_code.code = None;
    let mut not_open_nowhere = NOT_OPEN;
    not_open_nowhere.caret = None;
    let mut other_param = WITHOUT_CONTEXT;
    other_param.label = "cannot infer type for type parameter `T` declared on the type alias `Tag`";
    let mut no_caret = WITHOUT_CONTEXT;
    no_caret.caret = None;
    for (handle, diag) in [
        (None, NOT_OPEN),
        (None, WITHOUT_CONTEXT),
        (Some(()), ordinary),
        (Some(()), no_types),
        (Some(()), other_code),
        (Some(()), no_code),
        (Some(()), not_open_nowhere),
        (Some(()), other_param),
        (Some(()), no_caret),
    ] {
        let mut emitter = emitter();
        assert!(emitter.run_stage(handle, &diag).is_none(), "{diag:?}");
        assert_eq!(emitter.built.get(), 0, "{diag:?}");
    }
}
