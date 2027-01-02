//! Tests for the stages of the unimported types and the undeclared requirements: their gates, what
//! they make of the decisions, and the memory that they share, over a diagnostic, a buffer, and a
//! fact context of the test's own.

use std::cell::Cell;

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_claim::{Claim, FirstTake};
use cargo_cgp_facts::{
    ByteRangeReaderComponent, DefIdTypeProviderComponent, SpanTypeProviderComponent,
};
use cargo_cgp_plan::{ClassHelperComponent, ClassPlannerComponent, SpanPolicy};
use cargo_cgp_stage::{
    ArgumentReaderComponent, CanEditBuffer, CanRunStage, DiagnosticReaderComponent,
    DiagnosticTypeProviderComponent, FactCxBuilder, FactCxBuilderComponent,
    MessageSearcherComponent, Reshape, StageComponent,
};
use cargo_cgp_stage_testing::{ReadTestDiag, TestDiag};
use cargo_cgp_undeclared_requirements::{
    HelpUndeclaredRequirement, HelpUnimportedAbstractType, IllFormedTypeStage,
    PlanUndeclaredRequirement, PlanUnimportedAbstractType, UndeclaredRequirement,
    UndeclaredRequirementStage, UnimportedAbstractType, UnimportedAbstractTypeStage,
    UnimportedMemory,
};
use cgp::prelude::*;

use crate::undeclared_requirements::definition_cx::{
    IN_METHOD, Kind, PROVIDER_IMPL, ProgramCx, ReadRange, at, context_impl, declares, header,
    requires, shop,
};

/// The header of the test provider.
const HEADER: ByteRange = ByteRange { lo: 105, hi: 112 };

/// A context that runs the stages over one program, holds the buffered diagnostics, and counts the
/// fact contexts that it builds.
#[derive(HasField)]
struct TestEmitter {
    unimported_memory: UnimportedMemory<&'static str>,
    program: ProgramCx,
    buffered: Vec<TestDiag<ByteRange>>,
    /// The reshapes written into the buffer.
    written: Vec<Reshape>,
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

        DiagnosticTypeProviderComponent: UseType<TestDiag<ByteRange>>,
        SpanTypeProviderComponent: UseType<ByteRange>,
        DefIdTypeProviderComponent: UseType<&'static str>,
        ByteRangeReaderComponent: ReadRange,
        [DiagnosticReaderComponent, ArgumentReaderComponent, MessageSearcherComponent]: ReadTestDiag,
        FactCxBuilderComponent: CountProgramCx,
        StageComponent:
            FirstTake<Product![
                UnimportedAbstractTypeStage,
                UndeclaredRequirementStage,
                IllFormedTypeStage,
            ]>,

        @ClassPlannerComponent.UnimportedAbstractType: PlanUnimportedAbstractType,
        @ClassHelperComponent.UnimportedAbstractType: HelpUnimportedAbstractType,
        @ClassPlannerComponent.UndeclaredRequirement: PlanUndeclaredRequirement,
        @ClassHelperComponent.UndeclaredRequirement: HelpUndeclaredRequirement,
    }
}

impl CanEditBuffer for TestEmitter {
    fn drop_where(&mut self, is_sibling: &dyn Fn(&TestDiag<ByteRange>) -> bool) {
        self.buffered.retain(|diag| !is_sibling(diag));
    }

    /// Takes the reshaped diagnostic out of the buffer, and the later ones with it.
    fn reshape_first(
        &mut self,
        is_use: &dyn Fn(&TestDiag<ByteRange>) -> bool,
        reshape: Reshape,
    ) -> Option<ByteRange> {
        let first = self.buffered.iter().position(is_use)?;
        let caret = self.buffered[first].caret;
        self.buffered.retain(|diag| !is_use(diag));
        self.written.push(reshape);
        caret
    }
}

/// An emitter over `program` that has seen nothing.
fn emitter(program: ProgramCx) -> TestEmitter {
    TestEmitter {
        unimported_memory: UnimportedMemory::default(),
        program,
        buffered: Vec::new(),
        written: Vec::new(),
        built: Cell::new(0),
    }
}

/// The `E0220` on the type `type_name` of the context at `caret`.
fn missing_type(type_name: &'static str, caret: ByteRange) -> TestDiag<ByteRange> {
    TestDiag {
        code: Some(220),
        arguments: vec![
            ("assoc_kind", "type"),
            ("assoc_ident", type_name),
            ("qself", "__Context__"),
        ],
        caret: Some(caret),
        ..TestDiag::default()
    }
}

/// The `E0277` on a bound of the context at `caret`.
fn unmet_bound(caret: ByteRange) -> TestDiag<ByteRange> {
    TestDiag {
        code: Some(277),
        message: Some("the trait bound `__Context__: HasName` is not satisfied"),
        caret: Some(caret),
        ..TestDiag::default()
    }
}

/// The `E0425` on the bare name `Error` at `caret`.
fn unresolved(message: &'static str, caret: ByteRange) -> TestDiag<ByteRange> {
    TestDiag {
        code: Some(425),
        message: Some(message),
        caret: Some(caret),
        ..TestDiag::default()
    }
}

/// The reshape of `claim`, whose spans are `span`.
fn reshape_in(claim: Option<Claim<Reshape>>, span: SpanPolicy) -> Reshape {
    let Some(Claim::Take(reshape)) = claim else {
        panic!("the claim is no reshape: {claim:?}");
    };
    assert_eq!(reshape.span, span);
    reshape
}

/// The helps on the two requirements of the test provider.
const USES: &str = "declare it as a dependency with `#[uses(HasName)]`";
const IMPORT: &str = "import it with `#[use_type(HasErrorType.Error)]`";

// Property: a type is reported once for each definition that uses it, and another type of the same
//   definition on its own.
// Relies on: the decision's tests in `unimported_decision.rs`.
#[test]
fn a_type_is_reported_once_for_a_definition() {
    let mut program = shop();
    let scalar = declares("shop::HasScalarType", Kind::AbstractType, &["Scalar"]);
    program.traits.push(scalar);
    program
        .context_impls
        .push(context_impl("impl Second", 400, at(380, 395)));
    let owner = cargo_cgp_undeclared_requirements::ItemAround::<ProgramCx>::Impl("impl Second");
    program.around.push((at(440, 480), owner));
    let mut emitter = emitter(program);
    let reshape = reshape_in(
        emitter.run_stage(Some(()), &missing_type("Error", IN_METHOD)),
        SpanPolicy::Primary,
    );
    assert_eq!(
        reshape.plan.header,
        "[CGP-E035] the abstract type `Error` is used but not imported"
    );
    assert_eq!(reshape.helps, [IMPORT]);
    for (type_name, caret, is_new) in [
        ("Error", at(170, 175), false),
        ("Scalar", IN_METHOD, true),
        ("Error", at(460, 465), true),
        ("Error", at(460, 465), false),
    ] {
        let claim = emitter.run_stage(Some(()), &missing_type(type_name, caret));
        let is_reshape = matches!(claim, Some(Claim::Take(_)));
        assert_eq!(is_reshape, is_new, "`{type_name}` at {caret:?}");
        assert_eq!(claim == Some(Claim::Drop), !is_new);
    }
}

// Property: a provider's requirements are reported once, at the call of its macro, and each later
//   error on one of them in its impl is dropped, whether its message or a note names it.
// Relies on: the decision's tests in `requirement_decision.rs`.
#[test]
fn the_requirements_of_a_provider_are_reported_once() {
    let mut emitter = emitter(shop());
    let claim = emitter.run_stage(Some(()), &unmet_bound(HEADER));
    let reshape = reshape_in(claim, SpanPolicy::PrimaryCallSite);
    assert_eq!(
        reshape.plan.header,
        "[CGP-E036] the provider trait `Greeter` requires `HasName` and `HasErrorType` of the \
         context, but the provider `GreetHello` does not declare them"
    );
    assert_eq!(reshape.helps, [USES, IMPORT]);
    let repeat = emitter.run_stage(Some(()), &unmet_bound(at(142, 148)));
    assert_eq!(repeat, Some(Claim::Drop));
    let behind = TestDiag {
        message: Some("the trait bound `__Context__: HasField<Name>` is not satisfied"),
        notes: vec!["required for `__Context__` to implement `HasName`"],
        ..unmet_bound(HEADER)
    };
    assert_eq!(emitter.run_stage(Some(()), &behind), Some(Claim::Drop));
}

// Property: the report has its helps exactly when an attribute can hold each requirement and no
//   name stands for two items among them, and its header is the same without them.
// Concern: a requirement that the report of a bare type covers is not in the report, so its names
//   must not count.
// Handled: the names are compared among the requirements that are left.
#[test]
fn a_report_has_helps_only_for_what_an_attribute_can_hold() {
    let report = |change: fn(&mut ProgramCx), is_imported: bool| {
        let mut program = shop();
        change(&mut program);
        let mut emitter = emitter(program);
        if is_imported {
            emitter.run_stage(Some(()), &missing_type("Error", IN_METHOD));
        }
        let claim = emitter.run_stage(Some(()), &unmet_bound(HEADER));
        reshape_in(claim, SpanPolicy::PrimaryCallSite)
    };
    let whole = report(|_| {}, false);
    assert_eq!(whole.helps, [USES, IMPORT]);
    let shares_a_name: fn(&mut ProgramCx) = |program| {
        program.argument_types = vec![("HasErrorType", "one::HasName")];
    };
    for change in [
        shares_a_name,
        |program| program.undeclarable = vec![(PROVIDER_IMPL, "HasName")],
        |program| program.undeclarable = vec![(PROVIDER_IMPL, "HasErrorType")],
    ] {
        let without = report(change, false);
        assert!(without.helps.is_empty(), "{:?}", without.helps);
        assert_eq!(without.plan, whole.plan);
    }
    assert_eq!(report(shares_a_name, true).helps, [USES]);
}

// Property: an error on a requirement over every lifetime is one on the requirement, collected and
//   reported like any other, and one on another such bound is left.
#[test]
fn a_requirement_over_every_lifetime_is_reported() {
    let mut program = shop();
    let borrows = requires("shop::CanBorrow", "for<'b> CanBorrow<'b>", "?Context");
    program.required = vec![(PROVIDER_IMPL, borrows)];
    let over_lifetimes = |message| TestDiag {
        message: Some(message),
        ..unmet_bound(HEADER)
    };
    let unmet =
        over_lifetimes("the trait bound `for<'b> __Context__: CanBorrow<'b>` is not satisfied");
    let other =
        over_lifetimes("the trait bound `for<'b> __Context__: CanLend<'b>` is not satisfied");
    let mut emitter = emitter(program);
    emitter.collect_stage(Some(()), &other);
    assert!(emitter.unimported_memory.collected_impls.is_empty());
    emitter.collect_stage(Some(()), &unmet);
    assert_eq!(emitter.unimported_memory.collected_impls, [PROVIDER_IMPL]);
    let claim = emitter.run_stage(Some(()), &unmet);
    assert_eq!(
        reshape_in(claim, SpanPolicy::PrimaryCallSite).helps,
        ["declare it as a dependency with `#[uses(for<'b> CanBorrow<'b>)]`"]
    );
    assert_eq!(emitter.run_stage(Some(()), &unmet), Some(Claim::Drop));
    assert_eq!(emitter.run_stage(Some(()), &other), None);
}

// Property: an error on another bound of the context is left, before the report and after it, and
//   does not count as the report.
// Concern: a declaration of the requirements leaves that error, so nothing else would report it.
// Handled: the whole bound that the error names is compared with the requirements.
#[test]
fn an_error_on_another_bound_is_left() {
    let mut emitter = emitter(shop());
    let other = TestDiag {
        message: Some("the trait bound `__Context__: HasAge` is not satisfied"),
        notes: vec!["required for `__Context__` to implement `HasAges`"],
        ..unmet_bound(HEADER)
    };
    assert_eq!(emitter.run_stage(Some(()), &other), None);
    let claim = emitter.run_stage(Some(()), &unmet_bound(HEADER));
    assert!(matches!(claim, Some(Claim::Take(_))), "{claim:?}");
    assert_eq!(emitter.run_stage(Some(()), &other), None);
}

// Property: a requirement that an import satisfies is left out when the use in the same impl is
//   reported, before or after it, and the error is dropped when none is left.
// Concern: another provider's use of the type could explain the requirement.
// Handled: the memory holds the impl of each use.
#[test]
fn a_use_of_the_type_explains_its_requirement() {
    let use_of_error = missing_type("Error", IN_METHOD);
    let unmet_type = TestDiag {
        message: Some("the trait bound `__Context__: HasErrorType` is not satisfied"),
        ..unmet_bound(HEADER)
    };
    type Seen = fn(&mut TestEmitter, &TestDiag<ByteRange>);
    let seen: [(&str, Seen); 2] = [
        ("collected", |emitter, diag| {
            emitter.collect_stage(Some(()), diag)
        }),
        ("reported", |emitter, diag| {
            emitter.run_stage(Some(()), diag);
        }),
    ];
    for (how, see) in seen {
        let mut emitter = emitter(shop());
        see(&mut emitter, &use_of_error);
        let claim = emitter.run_stage(Some(()), &unmet_bound(HEADER));
        let reshape = reshape_in(claim, SpanPolicy::PrimaryCallSite);
        assert_eq!(reshape.helps, [USES], "{how}");

        let mut only_type = shop();
        only_type.required.remove(0);
        let mut emitter = self::emitter(only_type);
        see(&mut emitter, &use_of_error);
        let claim = emitter.run_stage(Some(()), &unmet_type);
        assert_eq!(claim, Some(Claim::Drop), "{how}");
        let repeat = emitter.run_stage(Some(()), &unmet_type);
        assert_eq!(repeat, Some(Claim::Drop), "{how}");
    }
    // The second provider lacks the same requirement and does not use the type.
    let mut program = shop();
    program
        .context_impls
        .push(context_impl("impl Second", 400, at(380, 395)));
    let second = header("shop::Greeter", "GreetSecond", Some("?Context"));
    program.headers.push(("impl Second", second));
    let requirement = requires("cgp::HasErrorType", "HasErrorType", "?Context");
    program.required.push(("impl Second", requirement));
    let mut emitter = emitter(program);
    emitter.collect_stage(Some(()), &use_of_error);
    let unmet_type = TestDiag {
        caret: Some(at(405, 410)),
        ..unmet_type
    };
    let claim = emitter.run_stage(Some(()), &unmet_type);
    assert_eq!(
        reshape_in(claim, SpanPolicy::PrimaryCallSite).helps,
        [IMPORT]
    );
}

// Property: a bare use of the type, buffered as an unresolved name, becomes the report, and the
//   requirement is left out. An error at another place, or of another code, stays.
// Concern: a name such as `Error<u8>` has the message of a bare use, and the import leaves it.
// Handled: the error has to stand at the place of a bare use.
#[test]
fn a_bare_name_in_the_impl_becomes_the_report() {
    const ERROR: &str = "cannot find type `Error` in this scope";
    let kept = [
        unresolved(ERROR, at(300, 305)),
        unresolved(ERROR, at(172, 177)),
        TestDiag {
            code: Some(412),
            ..unresolved(ERROR, IN_METHOD)
        },
        TestDiag {
            caret: None,
            ..unresolved(ERROR, IN_METHOD)
        },
    ];
    let mut program = shop();
    program.bare = vec![
        (PROVIDER_IMPL, "Error", IN_METHOD),
        (PROVIDER_IMPL, "Error", at(190, 195)),
    ];
    let mut emitter = emitter(program);
    emitter.buffered = kept.to_vec();
    emitter.buffered.push(unresolved(ERROR, IN_METHOD));
    emitter.buffered.push(unresolved(ERROR, at(190, 195)));
    let claim = emitter.run_stage(Some(()), &unmet_bound(HEADER));
    assert_eq!(reshape_in(claim, SpanPolicy::PrimaryCallSite).helps, [USES]);
    assert_eq!(emitter.buffered, kept);
    let helps: Vec<_> = emitter
        .written
        .iter()
        .map(|reshape| &reshape.helps)
        .collect();
    assert_eq!(helps, [&[IMPORT.to_owned()]]);
    // The use is remembered, so the same type of the same impl is no second report.
    let later = emitter.run_stage(Some(()), &missing_type("Error", IN_METHOD));
    assert_eq!(later, Some(Claim::Drop));
    assert_eq!(
        emitter.unimported_memory.reported.len(),
        1,
        "of {PROVIDER_IMPL}"
    );
}

// Property: the report of a type drops the buffered unresolved names at its bare uses, and no other
//   diagnostic, whether or not a requirement names the type.
// Concern: an unresolved name elsewhere, which the import leaves, would show only in the next run.
// Handled: only the errors at the places of the bare uses are dropped.
#[test]
fn a_report_drops_the_bare_uses_of_its_type() {
    const ERROR: &str = "cannot find type `Error` in this scope";
    let kept = [
        unresolved(ERROR, at(300, 305)),
        unresolved("cannot find type `Failure` in this scope", IN_METHOD),
        TestDiag {
            code: Some(412),
            ..unresolved(ERROR, at(190, 195))
        },
        TestDiag {
            caret: None,
            ..unresolved(ERROR, IN_METHOD)
        },
    ];
    let mut program = shop();
    program.required.clear();
    program.bare = vec![
        (PROVIDER_IMPL, "Error", at(110, 115)),
        (PROVIDER_IMPL, "Error", at(190, 195)),
    ];
    let mut emitter = emitter(program);
    emitter.buffered = kept.to_vec();
    emitter.buffered.push(unresolved(ERROR, at(110, 115)));
    emitter.buffered.push(unresolved(ERROR, at(190, 195)));
    let use_of_error = missing_type("Error", IN_METHOD);
    emitter.collect_stage(Some(()), &use_of_error);
    assert_eq!(
        emitter.buffered.len(),
        kept.len() + 2,
        "nothing is reported yet"
    );
    let claim = emitter.run_stage(Some(()), &use_of_error);
    assert_eq!(reshape_in(claim, SpanPolicy::Primary).helps, [IMPORT]);
    assert_eq!(emitter.buffered, kept);
}

/// The error on a type of the test provider that needs the import of `Error`, without a code.
fn ill_formed(caret: ByteRange) -> TestDiag<ByteRange> {
    TestDiag {
        code: None,
        message: Some(
            "the type `Option<<__Context__ as cgp::HasErrorType>::Error>` is not well-formed",
        ),
        ..unmet_bound(caret)
    }
}

/// The `E0276` on the method with such a type, whose label names it.
fn stricter_method() -> TestDiag<ByteRange> {
    TestDiag {
        code: Some(276),
        message: Some("impl has stricter requirements than trait"),
        notes: vec![
            "impl has extra requirement `Option<<__Context__ as cgp::HasErrorType>::Error> \
             well-formed`",
        ],
        ..unmet_bound(at(140, 148))
    }
}

// Property: an error on a type that needs a requirement is dropped once an error stands for the
//   requirement, or for the use of its type, reported or collected. Before that, it is left.
// Concern: a build that fails without any error, when the one that names the cause is lost.
// Handled: the stage looks for that error among the reported and the collected ones first.
// Relies on: the tests of `is_ill_formed_by_requirements` in `requirement_decision.rs`.
#[test]
fn a_type_that_needs_a_reported_requirement_is_dropped() {
    let causes = [unmet_bound(HEADER), missing_type("Error", IN_METHOD)];
    for follows in [ill_formed(IN_METHOD), stricter_method()] {
        for cause in &causes {
            let mut collected = emitter(shop());
            assert_eq!(collected.run_stage(Some(()), &follows), None, "no cause");
            collected.collect_stage(Some(()), cause);
            let claim = collected.run_stage(Some(()), &follows);
            assert_eq!(claim, Some(Claim::Drop), "{follows:?} after {cause:?}");

            let mut reported = emitter(shop());
            let claim = reported.run_stage(Some(()), cause);
            assert!(matches!(claim, Some(Claim::Take(_))), "{cause:?}");
            let claim = reported.run_stage(Some(()), &follows);
            assert_eq!(claim, Some(Claim::Drop), "{follows:?} after {cause:?}");
        }
    }
}

// Property: an error of the same kinds stays when a requirement does not explain it: on another
//   type, on a bound of the method's own, under another code, or in another provider.
#[test]
fn a_type_with_another_fault_is_left() {
    let mut program = shop();
    program
        .context_impls
        .push(context_impl("impl Second", 400, at(380, 395)));
    let second = header("shop::Greeter", "GreetSecond", Some("?Context"));
    program.headers.push(("impl Second", second));
    let requirement = requires("cgp::HasErrorType", "HasErrorType", "?Context");
    program.required.push(("impl Second", requirement));
    let mut emitter = emitter(program);
    emitter.collect_stage(Some(()), &unmet_bound(HEADER));
    for (diag, why) in [
        (
            TestDiag {
                message: Some("the type `Named<__Context__>` is not well-formed"),
                ..ill_formed(IN_METHOD)
            },
            "another type",
        ),
        (
            TestDiag {
                notes: vec!["impl has extra requirement `__Context__: HasAge`"],
                ..stricter_method()
            },
            "a bound of the method",
        ),
        (
            TestDiag {
                code: Some(308),
                ..ill_formed(IN_METHOD)
            },
            "another code",
        ),
        (
            ill_formed(at(460, 465)),
            "another provider, whose requirement has no error",
        ),
    ] {
        assert_eq!(emitter.run_stage(Some(()), &diag), None, "{why}");
    }
}

// Property: a diagnostic outside both gates is left, and no fact is asked about it, neither when it
//   is collected nor when it is decided.
// Concern: a query under an error of an early phase takes the diagnostic lock again.
// Handled: each stage builds the fact context after its gate.
#[test]
fn a_failure_outside_the_gate_asks_no_fact() {
    let of_type = |change: fn(&mut TestDiag<ByteRange>)| {
        let mut diag = missing_type("Error", IN_METHOD);
        change(&mut diag);
        diag
    };
    let of_bound = |change: fn(&mut TestDiag<ByteRange>)| {
        let mut diag = unmet_bound(HEADER);
        change(&mut diag);
        diag
    };
    for (handle, diag, why) in [
        (None, of_type(|_| {}), "a type without a handle"),
        (
            Some(()),
            of_type(|diag| diag.code = Some(576)),
            "another code",
        ),
        (
            Some(()),
            of_type(|diag| diag.caret = None),
            "a type without a caret",
        ),
        (
            Some(()),
            of_type(|diag| diag.arguments[0].1 = "constant"),
            "a constant",
        ),
        (
            Some(()),
            of_type(|diag| diag.arguments.truncate(1)),
            "no name",
        ),
        (
            Some(()),
            of_type(|diag| diag.arguments.truncate(2)),
            "no context",
        ),
        (None, of_bound(|_| {}), "a bound without a handle"),
        (
            Some(()),
            of_bound(|diag| diag.code = Some(271)),
            "a mismatch",
        ),
        (
            Some(()),
            of_bound(|diag| diag.caret = None),
            "a bound without a caret",
        ),
        (Some(()), of_bound(|diag| diag.message = None), "no message"),
        (
            Some(()),
            of_bound(|diag| {
                diag.message = Some("the trait bound `Context: HasName` is not satisfied");
            }),
            "another type",
        ),
        (
            None,
            ill_formed(IN_METHOD),
            "an ill-formed type without a handle",
        ),
        (
            Some(()),
            TestDiag {
                caret: None,
                ..ill_formed(IN_METHOD)
            },
            "an ill-formed type without a caret",
        ),
        (
            Some(()),
            TestDiag {
                message: Some("the type `Named<App>` is not well-formed"),
                ..ill_formed(IN_METHOD)
            },
            "a type without the context",
        ),
    ] {
        let mut emitter = emitter(shop());
        emitter.collect_stage(handle, &diag);
        assert_eq!(emitter.run_stage(handle, &diag), None, "{why}");
        assert_eq!(emitter.built.get(), 0, "{why}");
        assert_eq!(
            emitter.unimported_memory,
            UnimportedMemory::default(),
            "{why}"
        );
    }
}
