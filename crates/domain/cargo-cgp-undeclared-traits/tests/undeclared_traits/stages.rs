//! Tests for the stages of the undeclared traits and inner providers: their gates and what they
//! make of the decisions, over a diagnostic and a fact context of the test's own.

use std::cell::Cell;

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_claim::{Claim, FirstTake};
use cargo_cgp_facts::{SpanTypeProviderComponent, WrittenType};
use cargo_cgp_plan::{ClassPlannerComponent, SpanPolicy};
use cargo_cgp_stage::{
    ArgumentReaderComponent, CanRunStage, DiagnosticReaderComponent,
    DiagnosticTypeProviderComponent, FactCxBuilder, FactCxBuilderComponent,
    MessageSearcherComponent, Reshape, SpanReaderComponent, StageComponent,
};
use cargo_cgp_undeclared_traits::{
    MissingUseProvider, MissingUseProviderStage, PlanMissingUseProvider, PlanUndeclaredTrait,
    ReceiverType, UndeclaredTrait, UndeclaredTraitStage, behind_pointers, bounded_receiver_in_text,
};
use cgp::prelude::*;

use crate::undeclared_traits::call_cx::{
    CARET, FN_IMPL, Fixed, Kind, PROVIDER_IMPL, ProgramCx, at, call_in, declared, shop,
};
use crate::undeclared_traits::diag::{ReadTestDiag, TestDiag};

/// The message on a method whose bounds do not hold.
const METHOD_BOUNDS: &str =
    "the method `greet` exists for reference `&Self`, but its trait bounds were not satisfied";
/// The help on a type parameter without a bound.
const UNBOUNDED: &str = "items from traits can only be used if the type parameter is bounded by the \
                         trait";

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
        open { ClassPlannerComponent };

        DiagnosticTypeProviderComponent: UseType<TestDiag>,
        SpanTypeProviderComponent: UseType<ByteRange>,
        [
            ArgumentReaderComponent,
            DiagnosticReaderComponent,
            MessageSearcherComponent,
            SpanReaderComponent,
        ]: ReadTestDiag,
        FactCxBuilderComponent: CountProgramCx,
        StageComponent: FirstTake<Product![UndeclaredTraitStage, MissingUseProviderStage]>,

        @ClassPlannerComponent.UndeclaredTrait: PlanUndeclaredTrait,
        @ClassPlannerComponent.MissingUseProvider: PlanMissingUseProvider,
    }
}

/// An emitter over `program`.
fn emitter(program: ProgramCx) -> TestEmitter {
    TestEmitter {
        program,
        built: Cell::new(0),
    }
}

/// A program where a function calls `greet` on its context.
fn undeclared() -> ProgramCx {
    let mut program = shop();
    program.calls = vec![call_in(FN_IMPL, 1, "greet", None)];
    program.receivers = vec![(1, ReceiverType::<ProgramCx>::Parameter("?Self"))];
    for path in ["shop::CanGreet", "fns::Greet"] {
        program.fixed.push(Fixed {
            call: 1,
            function: path,
            leading: vec!["?Self"],
            skip_receiver: true,
            arguments: Vec::new(),
        });
    }
    let blanket = declared("fns::Greet", Kind::Blanket, 50, "greet");
    program.traits.push(blanket);
    program
}

/// A program where a provider calls `Inner::greet`.
fn not_imported() -> ProgramCx {
    let mut program = shop();
    let inner = WrittenType::<ProgramCx>::Param("greet::Inner");
    program.calls = vec![call_in(PROVIDER_IMPL, 1, "greet", Some(inner))];
    program
}

/// The `E0599` with `message` and `help` at the caret, on the context where the message is no text.
fn error(message: Option<&'static str>, help: Option<&'static str>) -> TestDiag {
    TestDiag {
        code: Some(599),
        message,
        help,
        ty: message.is_none().then_some("Self"),
        caret: Some(CARET),
        note: None,
    }
}

/// The header of the reshape that `claim` holds, or `None` for another claim.
fn reshaped(claim: Option<Claim<Reshape<TestEmitter>>>) -> Option<String> {
    let Some(Claim::Take(reshape)) = claim else {
        return None;
    };
    assert_eq!(reshape.fix, None);
    assert_eq!(reshape.span, SpanPolicy::Primary);
    Some(reshape.plan.header)
}

// Property: an undeclared trait is reshaped for either shape of its error, and the places of the
//   notes choose among the traits of one name. One that is declared under its provider trait drops
//   the error.
// Relies on: the decision's tests in `undeclared_trait_decision.rs`.
#[test]
fn an_undeclared_trait_is_reshaped_or_dropped() {
    let header = |name: &str| {
        format!("[CGP-E030] the trait `{name}` is used but not declared as a dependency")
    };
    for diag in [
        error(Some(METHOD_BOUNDS), None),
        error(None, Some(UNBOUNDED)),
    ] {
        let claim = emitter(undeclared()).run_stage(Some(()), &diag);
        assert_eq!(reshaped(claim), Some(header("CanGreet")));
        let mut noted = diag;
        noted.note = Some(at(50, 60));
        let claim = emitter(undeclared()).run_stage(Some(()), &noted);
        assert_eq!(reshaped(claim), Some(header("Greet")));
        let mut misused = undeclared();
        misused.misused = vec![(FN_IMPL, "shop::Greeter")];
        let claim = emitter(misused).run_stage(Some(()), &diag);
        assert_eq!(claim, Some(Claim::Drop));
    }
}

// Property: an undeclared trait is reshaped only where the error names the context as the type that
//   the call is on, in its text or as its argument `ty`. Without a type, the error is left.
#[test]
fn a_call_on_another_type_than_the_context_is_left() {
    let mut of_argument = error(None, Some(UNBOUNDED));
    let messages = [
        "the method `greet` exists for struct `String`, but its trait bounds were not satisfied",
        "the method `greet` exists for reference `&Value`, but its trait bounds were not satisfied",
        "the type `Self` lacks `greet`: its trait bounds were not satisfied",
    ];
    for message in messages {
        let claim = emitter(undeclared()).run_stage(Some(()), &error(Some(message), None));
        assert_eq!(claim, None, "{message}");
    }
    for (ty, taken) in [
        (Some("&mut Self"), true),
        (Some("Arc<Self>"), true),
        (Some("Option<Self>"), false),
        (Some("Value"), false),
        (None, false),
    ] {
        of_argument.ty = ty;
        let claim = emitter(undeclared()).run_stage(Some(()), &of_argument);
        assert_eq!(claim.is_some(), taken, "{ty:?}");
    }
}

// Property: the type is what stands in backticks before the closing words of the message (the doc
//   of `bounded_receiver_in_text`).
#[test]
fn a_method_bounds_message_names_its_type() {
    for (message, expected) in [
        (METHOD_BOUNDS, Some("&Self")),
        (
            "the associated function or constant `new` exists for struct `Pair<u8, [bool; 2]>`, but \
             its trait bounds were not satisfied",
            Some("Pair<u8, [bool; 2]>"),
        ),
        ("no method named `greet` found for struct `App`", None),
        ("the method `greet` exists for struct `App`", None),
        ("trait bounds were not satisfied", None),
    ] {
        assert_eq!(bounded_receiver_in_text(message), expected, "{message}");
    }
}

// Property: every reference goes, with its lifetime and its `mut`, and every standard pointer
//   around the whole type, in any order and at any depth. Nothing else goes (the doc of
//   `behind_pointers`).
// Concern: a type that only holds a pointer, or whose name ends like one, is no pointer itself.
#[test]
fn a_type_is_read_behind_its_pointers() {
    let types = [
        "App",
        "Option<&'a App>",
        "Vec<Box<App>>",
        "MyBox<App>",
        "dyn Fn(&App) -> Box<u8>",
        "mutable",
        "[u8]",
    ];
    let pointers = [
        ("&", ""),
        ("&mut ", ""),
        ("&'a ", ""),
        ("&'static mut ", ""),
        ("&'_ ", ""),
        ("Box<", ">"),
        ("Rc<", ">"),
        ("Arc<", ">"),
        ("Pin<", ">"),
    ];
    for ty in types {
        assert_eq!(behind_pointers(ty), ty);
        for (open, close) in pointers {
            let once = format!("{open}{ty}{close}");
            assert_eq!(behind_pointers(&once), ty, "{once}");
            for (open, close) in pointers {
                let twice = format!("{open}{once}{close}");
                assert_eq!(behind_pointers(&twice), ty, "{twice}");
            }
        }
    }
}

// Property: an inner provider is reshaped for the error of a type parameter alone.
// Relies on: the decision's tests in `missing_use_provider_decision.rs`.
#[test]
fn an_inner_provider_is_reshaped() {
    let mut emitter = emitter(not_imported());
    assert_eq!(
        reshaped(emitter.run_stage(Some(()), &error(None, Some(UNBOUNDED)))).as_deref(),
        Some("[CGP-E031] the inner provider `Inner` is used but not imported")
    );
    let of_method = error(Some(METHOD_BOUNDS), None);
    assert_eq!(emitter.run_stage(Some(()), &of_method), None);
}

// Property: a diagnostic without the code, one of the two texts, a caret, or a handle is left, and
//   no fact is asked about it.
// Concern: an `E0599` on a variant arrives while the compiler reads an impl, and a query then
//   panics or blocks.
// Handled: each stage builds the fact context after its gate.
#[test]
fn a_failure_outside_the_gate_asks_no_fact() {
    let diag = error(Some(METHOD_BOUNDS), Some(UNBOUNDED));
    let without = |change: fn(&mut TestDiag)| {
        let mut diag = diag;
        change(&mut diag);
        diag
    };
    for (handle, diag, why) in [
        (None, diag, "no handle"),
        (
            Some(()),
            without(|diag| diag.code = Some(277)),
            "another code",
        ),
        (Some(()), without(|diag| diag.code = None), "no code"),
        (Some(()), without(|diag| diag.caret = None), "no caret"),
        (Some(()), error(None, None), "no text"),
        (
            Some(()),
            error(
                Some("no variant named `Red` found"),
                Some("there is a variant `red`"),
            ),
            "a variant",
        ),
        (
            Some(()),
            error(None, Some(METHOD_BOUNDS)),
            "the message as a help",
        ),
    ] {
        for program in [undeclared(), not_imported()] {
            let mut emitter = emitter(program);
            assert_eq!(emitter.run_stage(handle, &diag), None, "{why}");
            assert_eq!(emitter.built.get(), 0, "{why}");
        }
    }
}
