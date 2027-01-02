//! Tests for the stages of the misused traits: their gates, what they make of the decisions, and
//! what they remember, over a diagnostic, a buffer, and a fact context of the test's own.

use std::cell::Cell;

use cargo_cgp_byte_range::ByteRange;
use cargo_cgp_claim::{Claim, FirstTake};
use cargo_cgp_facts::{ByteRangeReaderComponent, SpanTypeProviderComponent};
use cargo_cgp_plan::{ClassHelperComponent, ClassPlannerComponent, SpanPolicy};
use cargo_cgp_stage::{
    CanEditBuffer, CanRunStage, DiagnosticReaderComponent, DiagnosticTypeProviderComponent,
    FactCxBuilder, FactCxBuilderComponent, MessageSearcherComponent, Reshape, StageComponent,
};
use cargo_cgp_stage_testing::{ReadTestDiag, TestDiag};
use cargo_cgp_trait_misuse::{
    ArgumentKind, BoundedType, CgpImplMisuse, CgpImplMisuseStage, CgpImplMisuses,
    ConsumerTraitInProviderBound, ConsumerTraitInProviderImpl, FollowsFromMissingMacro as _,
    HelpConsumerTraitInProviderBound, HelpConsumerTraitInProviderImpl, HelpNonCgpTraitInCgpImpl,
    HelpProviderImplWithoutMacro, HelpProviderTraitInUses, ImplForType, IsMisdirectedImpl as _,
    MissingMarkerImpl, NonCgpTraitInCgpImpl, PlanConsumerTraitInProviderBound,
    PlanConsumerTraitInProviderImpl, PlanNonCgpTraitInCgpImpl, PlanProviderImplWithoutMacro,
    PlanProviderTraitInUses, ProviderImplWithoutMacro, ProviderTraitInUses,
    ProviderTraitInUsesStage, ReportMacrolessProvider, SelfType,
};
use cgp::core::component::UseDispatch;
use cgp::prelude::*;

use crate::trait_misuse::misuse_cx::{
    At, CALL, ProgramCx, ReadRangeOfAt, at, bound, provider_impl, shop, written,
};

/// The name of the consumer trait in the header of the test program.
const HEADER: (u32, u32) = (105, 113);
/// The name of the provider trait in its dependency.
const USED: (u32, u32) = (150, 157);
/// The type of its provider impl by hand.
const BY_HAND: (u32, u32) = (300, 306);

/// The message on a provider without its marker.
const NO_MARKER: &str = "the trait bound `ByHand: IsProviderFor<GreeterComponent, C>` is not \
                         satisfied";

/// What the impl by hand lacks, as [`NO_MARKER`] says it.
fn missing_marker() -> MissingMarkerImpl {
    MissingMarkerImpl {
        bound: "ByHand: IsProviderFor<GreeterComponent, C>".to_owned(),
        params: vec!["C".to_owned()],
    }
}

/// The place of the bytes of `range`.
fn place(range: (u32, u32)) -> At {
    at(range.0, range.1)
}

/// A program with an impl whose header names a consumer trait and which depends on a provider
/// trait, and with a provider impl by hand.
fn misused_shop() -> ProgramCx {
    let header = written("shop::CanGreet", place(HEADER), &[]);
    let used = written("shop::Reader", place(USED), &[(ArgumentKind::Type, "u8")]);
    let mut program = shop();
    program.context_impls = vec![provider_impl(
        header,
        vec![bound(BoundedType::Context, used)],
    )];
    let by_hand = ImplForType::<ProgramCx> {
        self_type: SelfType::<ProgramCx>::Provider("shop::ByHand"),
        trait_did: Some("shop::Greeter"),
        is_header_from_macro: false,
        params: vec!["C".to_owned()],
    };
    program.type_impls = vec![(place(BY_HAND), by_hand)];
    program
}

/// A context that runs the stages, holds the buffered diagnostics, and counts the fact contexts
/// that it builds.
#[derive(HasField)]
struct TestEmitter {
    cgp_impl_misuses: CgpImplMisuses,
    missing_marker_impls: Vec<MissingMarkerImpl>,
    buffered: Vec<TestDiag<At>>,
    built: Cell<usize>,
}

/// Gives the program of the tests, over a handle that stands for the compiler's.
#[cgp_impl(new CountProgramCx)]
impl<'a> FactCxBuilder<'a, ()> for TestEmitter {
    type FactCx = ProgramCx;

    fn fact_cx(&'a self, _handle: ()) -> ProgramCx {
        self.built.set(self.built.get() + 1);
        misused_shop()
    }
}

delegate_components! {
    TestEmitter {
        open { ClassHelperComponent, ClassPlannerComponent };

        DiagnosticTypeProviderComponent: UseType<TestDiag<At>>,
        SpanTypeProviderComponent: UseType<At>,
        ByteRangeReaderComponent: ReadRangeOfAt,
        [DiagnosticReaderComponent, MessageSearcherComponent]: ReadTestDiag,
        FactCxBuilderComponent: CountProgramCx,
        StageComponent: FirstTake<Product![
            CgpImplMisuseStage,
            ProviderTraitInUsesStage,
            ReportMacrolessProvider,
        ]>,

        @ClassPlannerComponent.CgpImplMisuse: UseDispatch,
        @ClassHelperComponent.CgpImplMisuse: UseDispatch,
        @ClassPlannerComponent.ConsumerTraitInProviderImpl: PlanConsumerTraitInProviderImpl,
        @ClassHelperComponent.ConsumerTraitInProviderImpl: HelpConsumerTraitInProviderImpl,
        @ClassPlannerComponent.NonCgpTraitInCgpImpl: PlanNonCgpTraitInCgpImpl,
        @ClassHelperComponent.NonCgpTraitInCgpImpl: HelpNonCgpTraitInCgpImpl,
        @ClassPlannerComponent.ConsumerTraitInProviderBound: PlanConsumerTraitInProviderBound,
        @ClassHelperComponent.ConsumerTraitInProviderBound: HelpConsumerTraitInProviderBound,
        @ClassPlannerComponent.ProviderTraitInUses: PlanProviderTraitInUses,
        @ClassHelperComponent.ProviderTraitInUses: HelpProviderTraitInUses,
        @ClassPlannerComponent.ProviderImplWithoutMacro: PlanProviderImplWithoutMacro,
        @ClassHelperComponent.ProviderImplWithoutMacro: HelpProviderImplWithoutMacro,
    }
}

impl CanEditBuffer for TestEmitter {
    fn drop_where(&mut self, is_sibling: &dyn Fn(&TestDiag<At>) -> bool) {
        self.buffered.retain(|diag| !is_sibling(diag));
    }

    fn reshape_first(
        &mut self,
        _is_use: &dyn Fn(&TestDiag<At>) -> bool,
        _reshape: Reshape,
    ) -> Option<At> {
        unreachable!("no stage here reshapes a buffered diagnostic");
    }
}

/// An emitter that has seen nothing.
fn emitter() -> TestEmitter {
    TestEmitter {
        cgp_impl_misuses: None,
        missing_marker_impls: Vec::new(),
        buffered: Vec::new(),
        built: Cell::new(0),
    }
}

/// The header of the reshape that `claim` holds, or `None` for another claim.
fn reshaped(claim: Option<Claim<Reshape>>) -> Option<String> {
    let Some(Claim::Take(reshape)) = claim else {
        return None;
    };
    assert_eq!(reshape.span, SpanPolicy::Primary);
    Some(reshape.plan.header)
}

/// The error `code` with `message` at `caret`.
fn error(code: u32, message: &'static str, caret: At) -> TestDiag<At> {
    TestDiag {
        code: Some(code),
        message: Some(message),
        caret: Some(caret),
        ..TestDiag::default()
    }
}

/// The `E0107` on the misused name of the header.
fn misused_header() -> TestDiag<At> {
    error(107, "trait takes 0 generic arguments", place(HEADER))
}

/// An emitter that has reported the misused header.
fn reported() -> TestEmitter {
    let mut emitter = emitter();
    let claim = emitter.run_stage(Some(()), &misused_header());
    assert!(reshaped(claim).is_some());
    emitter
}

/// The mistake of a bound in the impl of the test program that names a consumer trait.
fn misused_bound() -> CgpImplMisuse {
    CgpImplMisuse::ConsumerTraitInProviderBound(ConsumerTraitInProviderBound {
        consumer: "CanGreet".to_owned(),
        provider: "Greeter".to_owned(),
        arguments: Vec::new(),
    })
}

/// Errors that follow from the misused header, and others at the same places or elsewhere, each
/// with whether it follows.
fn siblings() -> Vec<(TestDiag<At>, bool, &'static str)> {
    let name = place(HEADER);
    let body = at(150, 151);
    let mut noted = error(308, "mismatched types", body);
    noted.notes = vec!["expected `&__Context__`"];
    let mut labelled = error(308, "mismatched types", body);
    labelled.labels = vec!["expected `&__Context__`"];
    let mut placeless = error(425, "cannot find type", body);
    placeless.caret = None;
    let mut codeless = error(425, "cannot find type", body);
    codeless.code = None;
    vec![
        (
            error(425, "cannot find type", name),
            true,
            "on the trait's name",
        ),
        (
            error(425, "cannot find value", body),
            false,
            "a name of the program's own in the impl",
        ),
        (
            error(425, "cannot find type", CALL),
            false,
            "at the attribute",
        ),
        (error(186, "`&self` declaration", body), true, "`E0186`"),
        (
            error(186, "`&self` declaration", at(200, 210)),
            false,
            "a method after the impl",
        ),
        (
            error(207, "unconstrained", CALL),
            true,
            "the context without a constraint",
        ),
        (
            error(207, "unconstrained", body),
            false,
            "a parameter of the program's own",
        ),
        (
            error(425, "cannot find type", at(95, 100)),
            false,
            "between them",
        ),
        (
            error(425, "cannot find type", at(200, 210)),
            false,
            "after the impl",
        ),
        (
            error(308, "found `__Context__`", body),
            true,
            "named in the message",
        ),
        (
            error(308, "found `__Context__`", CALL),
            true,
            "named at the attribute",
        ),
        (
            error(308, "found `__Context__`", at(200, 210)),
            false,
            "named after the impl",
        ),
        (noted, true, "named in a note"),
        (labelled, false, "named in a label alone"),
        (
            error(308, "mismatched types", body),
            false,
            "a mismatch of the program's own",
        ),
        (error(599, "no method named", body), false, "another code"),
        (
            error(107, "takes 1 generic argument", at(180, 185)),
            false,
            "an arity mistake",
        ),
        (placeless, false, "no caret"),
        (codeless, false, "no code"),
    ]
}

// Property: the error on a misused name is reshaped, and the buffered errors that follow from it
//   are dropped. An error that follows later is dropped as it arrives. Each other one is left.
// Concern: an error of the program's own in the same impl would be dropped with the mistake, such
//   as one on a misspelled name or an unused parameter.
// Handled: an unresolved name counts only on the name of the trait, and a parameter without a
//   constraint only at the attribute. A mismatch counts only when a message of it names the
//   generated context.
#[test]
fn the_errors_that_follow_from_a_misused_header_are_dropped() {
    let mut emitter = emitter();
    emitter.buffered = siblings().into_iter().map(|(diag, _, _)| diag).collect();
    let claim = emitter.run_stage(Some(()), &misused_header());
    assert_eq!(
        reshaped(claim).as_deref(),
        Some(
            "[CGP-E032] `CanGreet` is a consumer trait, but a `#[cgp_impl]` provider must \
             implement its provider trait `Greeter`"
        )
    );
    let kept = siblings().into_iter().filter(|(_, follows, _)| !follows);
    let kept: Vec<_> = kept.map(|(diag, _, _)| diag).collect();
    assert_eq!(emitter.buffered, kept);
    for (diag, follows, why) in siblings() {
        let claim = emitter.run_stage(Some(()), &diag);
        assert_eq!(claim, follows.then_some(Claim::Drop), "{why}");
    }
}

// Property: a misused trait in a bound has no error of a wrong header, and only a mismatch that
//   names the generated context follows from it.
// Concern: a misspelled name in the body of a higher-order provider would be dropped with the
//   mistake in its bound.
// Handled: the header of such an impl is right, so an error of its kinds is the program's own.
#[test]
fn a_misused_bound_drops_no_error_of_a_wrong_header() {
    let mut emitter = reported();
    let misuses = emitter.cgp_impl_misuses.as_mut().expect("the look");
    misuses[0].misuse = misused_bound();
    for (diag, follows, why) in siblings() {
        let follows = follows && diag.code == Some(308);
        let claim = emitter.run_stage(Some(()), &diag);
        assert_eq!(claim, follows.then_some(Claim::Drop), "{why}");
    }
}

// Property: the mistakes are looked for once, at the first `E0107` with a handle, and no other
//   error leads to a look.
// Concern: the `E0425` of the same mistake arrives during name resolution, when a query to the
//   compiler panics or blocks.
// Handled: the stage builds the fact context for an `E0107` alone. One without a handle leaves the
//   look to the next.
#[test]
fn only_an_arity_error_starts_the_look() {
    let mut emitter = emitter();
    for code in [425, 186, 207, 308] {
        let early = error(code, "found `__Context__`", at(150, 151));
        assert_eq!(emitter.run_stage(Some(()), &early), None, "`E0{code}`");
    }
    assert_eq!(emitter.run_stage(None, &misused_header()), None);
    assert_eq!(emitter.built.get(), 0);
    assert_eq!(emitter.cgp_impl_misuses, None, "nothing was looked for");
    assert!(reshaped(emitter.run_stage(Some(()), &misused_header())).is_some());
    assert_eq!(emitter.built.get(), 1);
    assert!(reshaped(emitter.run_stage(Some(()), &misused_header())).is_some());
    assert_eq!(emitter.built.get(), 1, "the mistakes are remembered");
}

// Property: an `E0107` that is collected starts the look too, so the mistakes are known before any
//   diagnostic of the queue is transformed. Another error, and one without a handle, does not.
// Concern: a check that fails for the wrong header alone can stand before the `E0107` in the queue.
// Handled: the stage collects over the whole queue first.
#[test]
fn a_collected_arity_error_starts_the_look() {
    let mut emitter = emitter();
    emitter.collect_stage(Some(()), &error(186, "no receiver", at(150, 151)));
    emitter.collect_stage(None, &misused_header());
    assert_eq!((emitter.built.get(), &emitter.cgp_impl_misuses), (0, &None));
    emitter.collect_stage(Some(()), &misused_header());
    let misuses = emitter.cgp_impl_misuses.as_ref().expect("the look");
    let place = misuses[0].impl_block;
    assert!(emitter.is_misdirected_impl(place));
    assert!(reshaped(emitter.run_stage(Some(()), &misused_header())).is_some());
    assert_eq!(emitter.built.get(), 1, "the mistakes are remembered");
}

// Property: an impl is a misdirected one exactly when a mistake of its header is that it names a
//   consumer trait. None is before the look.
#[test]
fn a_misdirected_impl_is_known_by_its_place() {
    let mut emitter = reported();
    let misuses = emitter.cgp_impl_misuses.as_mut().expect("the look");
    let place = misuses[0].impl_block;
    let elsewhere = ByteRange {
        hi: place.hi + 1,
        ..place
    };
    assert!(emitter.is_misdirected_impl(place));
    assert!(!emitter.is_misdirected_impl(elsewhere));
    assert!(
        !self::emitter().is_misdirected_impl(place),
        "before the look"
    );
    let misuses = emitter.cgp_impl_misuses.as_mut().expect("the look");
    misuses[0].misuse = misused_bound();
    assert!(!emitter.is_misdirected_impl(place), "a bound's");
}

// Property: an `E0107` on a provider trait in a dependency is reshaped, and one elsewhere, of
//   another code, without a caret, or without a handle is not.
// Relies on: the decision's tests in `uses_decision.rs`.
#[test]
fn a_provider_trait_in_uses_is_reshaped() {
    let used = error(107, "missing generics", place(USED));
    let claim = emitter().run_stage(Some(()), &used);
    assert_eq!(
        reshaped(claim).as_deref(),
        Some(
            "[CGP-E037] `Reader` is a provider trait and cannot be a `#[uses]` dependency; a \
             dependency names its consumer trait `CanRead`"
        )
    );
    let mut placeless = used.clone();
    placeless.caret = None;
    for (handle, diag, why) in [
        (None, used, "no handle"),
        (Some(()), placeless, "no caret"),
        (
            Some(()),
            error(107, "missing generics", at(0, 1)),
            "elsewhere",
        ),
        (
            Some(()),
            error(782, "missing generics", place(USED)),
            "another code",
        ),
    ] {
        assert_eq!(emitter().run_stage(handle, &diag), None, "{why}");
    }
}

// Property: the `E0277` on a provider's missing marker is reshaped, and what it lacks is remembered
//   once, whether the diagnostic was collected first or not.
// Relies on: the decision's tests in `provider_impl_decision.rs`.
#[test]
fn a_provider_without_its_macro_is_reported_and_remembered() {
    let diag = error(277, NO_MARKER, place(BY_HAND));
    for collected in [0, 1, 2] {
        let mut emitter = emitter();
        for _ in 0..collected {
            emitter.collect_stage(Some(()), &diag);
            assert_eq!(emitter.missing_marker_impls, [missing_marker()]);
        }
        assert_eq!(
            reshaped(emitter.run_stage(Some(()), &diag)).as_deref(),
            Some(
                "[CGP-E039] the impl of `Greeter` for `ByHand` is written without `#[cgp_provider]`"
            )
        );
        assert_eq!(emitter.missing_marker_impls, [missing_marker()]);
    }
}

// Property: a diagnostic without the code, the marker in its message, a caret, or a handle is left
//   and not collected, and no fact is asked about it.
// Concern: a fact may query the compiler, which panics or blocks while an early diagnostic is
//   emitted.
// Handled: the stage builds the fact context after its gate.
#[test]
fn a_failure_outside_the_gate_asks_no_fact() {
    let diag = error(277, NO_MARKER, place(BY_HAND));
    let without = |change: fn(&mut TestDiag<At>)| {
        let mut diag = diag.clone();
        change(&mut diag);
        diag
    };
    for (handle, diag, why) in [
        (None, diag.clone(), "no handle"),
        (
            Some(()),
            without(|diag| diag.code = Some(599)),
            "another code",
        ),
        (Some(()), without(|diag| diag.code = None), "no code"),
        (Some(()), without(|diag| diag.message = None), "no message"),
        (
            Some(()),
            without(|diag| diag.message = Some("the trait bound `ByHand: Clone` is not satisfied")),
            "another trait",
        ),
        (
            Some(()),
            without(|diag| diag.message = Some("`IsProviderFor` is in this message")),
            "no bound",
        ),
        (Some(()), without(|diag| diag.caret = None), "no caret"),
    ] {
        let mut emitter = emitter();
        emitter.collect_stage(handle, &diag);
        assert_eq!(emitter.run_stage(handle, &diag), None, "{why}");
        assert_eq!(emitter.built.get(), 0, "{why}");
        assert_eq!(emitter.missing_marker_impls, [], "{why}");
    }
}

// Property: once an impl without its macro is remembered, a message elsewhere on a marker that the
//   macro would write for the impl follows from the mistake. One on another provider, for another
//   component, or on another trait does not.
// Relies on: the tests of `is_instance_of_bound` in `cargo-cgp-bound-text`.
#[test]
fn a_failure_that_the_missing_macro_explains_is_known() {
    const ON_APP: &str = "the trait bound `ByHand: IsProviderFor<GreeterComponent, App>` is not \
                          satisfied";
    assert!(
        !emitter().follows_from_missing_macro(ON_APP),
        "nothing known"
    );
    let mut emitter = emitter();
    emitter.collect_stage(Some(()), &error(277, NO_MARKER, place(BY_HAND)));
    for (message, follows) in [
        (ON_APP, true),
        (
            "the trait bound `Other: IsProviderFor<GreeterComponent, App>` is not satisfied",
            false,
        ),
        (
            "the trait bound `ByHand: IsProviderFor<ReaderComponent, App>` is not satisfied",
            false,
        ),
        (
            "the trait bound `ByHand: Greeter<App>` is not satisfied",
            false,
        ),
        ("`ByHand` fails", false),
    ] {
        assert_eq!(
            emitter.follows_from_missing_macro(message),
            follows,
            "{message}"
        );
    }
}
