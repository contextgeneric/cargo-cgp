//! Tests for the resolver's step over a context that answers in the anchors' place: which
//! diagnostics it asks about, and what it writes for each answer.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use cargo_cgp_cause::LeafTypeProviderComponent;
use cargo_cgp_emitter::Resolution;
use cargo_cgp_leaf::{ConsumerFailure, Leaf, RealLeaf, Resolved, ResolvedClass};
use cargo_cgp_rewrite::{ComponentNameMap, ComponentTraitNames};
use cargo_cgp_rustc_anchors::{AnchorInput, CanResolveFailure};
use cargo_cgp_rustc_diag::push_suggestion;
use cargo_cgp_rustc_method_calls::CanFindLeftOutContext;
use cargo_cgp_rustc_overflow::CanExplainOverflow;
use cargo_cgp_rustc_resolver::ResolveOrRewrite as _;
use cargo_cgp_rustc_testing::with_source;
use cargo_cgp_stage::{
    UnprovableContext, UnprovableRequirement, UnprovableRequirementReader,
    UnprovableRequirementReaderComponent,
};
use cargo_cgp_trait_misuse::{CgpImplMisuses, MissingMarkerImpl};
use cargo_cgp_wiring_overflow::{OverflowExplanation, WiringOverflow};
use cargo_cgp_wording_wiring::SharedWordings;
use cgp::prelude::*;
use rustc_errors::codes::{E0119, E0271, E0275, E0277, E0308, E0599};
use rustc_errors::{
    DiagArgValue, DiagInner, DiagMessage, ErrCode, Level, MultiSpan, Style, Subdiag, Sublevel,
    Suggestions,
};
use rustc_span::Span;

/// The emitter's context, with the names behind one component, the impls that lack a marker, and
/// the requirements that a wrong name in the wiring leaves unprovable.
#[derive(HasField)]
struct TestEmitter {
    names: ComponentNameMap,
    cgp_impl_misuses: CgpImplMisuses,
    missing_marker_impls: Vec<MissingMarkerImpl>,
    unprovable: Vec<UnprovableRequirement>,
}

/// Gives the requirements that the context holds.
#[cgp_impl(new CopyRequirements)]
impl UnprovableRequirementReader {
    fn unprovable_requirements(
        &self,
        #[implicit] unprovable: &Vec<UnprovableRequirement>,
    ) -> Vec<UnprovableRequirement> {
        unprovable.clone()
    }
}

delegate_components! {
    TestEmitter {
        namespace DefaultNamespace;

        @cargo_cgp.wording: SharedWordings,
        LeafTypeProviderComponent: UseType<Leaf>,
        UnprovableRequirementReaderComponent: CopyRequirements,
    }
}

fn emitter() -> TestEmitter {
    TestEmitter {
        names: ComponentNameMap::new(|| {
            let names = ComponentTraitNames {
                consumer: "CanGreet".to_owned(),
                provider: "Greeter".to_owned(),
                params: 0,
            };
            HashMap::from([("GreeterComponent".to_owned(), names)])
        }),
        cgp_impl_misuses: None,
        missing_marker_impls: Vec::new(),
        unprovable: Vec::new(),
    }
}

/// The answer on an overflow.
type Explains = fn() -> OverflowExplanation;

/// Makes the diagnostic of a case for its caret.
type Build<'a> = &'a dyn Fn(Span) -> DiagInner;

/// Answers in the place of the anchors and of the walk behind an overflow, and records for each
/// question to the anchors whether it is about a call of a data operation alone.
#[derive(Default)]
struct Answers {
    asked: RefCell<Vec<bool>>,
    resolves: bool,
    overflow: Option<Explains>,
    leaves_out_context: bool,
}

impl CanFindLeftOutContext for &Answers {
    fn leaves_out_context(&self, _caret: Span, trait_path: &str, _function: Span) -> bool {
        assert_eq!(trait_path, "Greeter");
        self.leaves_out_context
    }
}

impl CanResolveFailure for &Answers {
    fn resolve_failure(&self, input: &AnchorInput<'_>) -> Option<(Resolved, bool)> {
        self.asked.borrow_mut().push(input.data_call_only);
        self.resolves.then(|| {
            let resolved = Resolved {
                growing: None,
                context: "App".to_owned(),
                consumers: vec!["CanGreet".to_owned()],
                class: ResolvedClass::Consumer(ConsumerFailure),
                subject_is_context: true,
                causes: cargo_cgp_cause::Causes::<RealLeaf>::default(),
            };
            (resolved, false)
        })
    }
}

impl CanExplainOverflow for &Answers {
    fn explain_overflow(&self, _caret: Span, requirement: &str) -> Option<OverflowExplanation> {
        assert_eq!(requirement, "App: CanUseComponent<GreeterComponent>");
        self.overflow.map(|answer| answer())
    }
}

/// The explanation of a cycle below `consumer`, or below a trait that is no consumer trait.
fn endless(consumer: Option<&str>) -> OverflowExplanation {
    OverflowExplanation::Endless {
        overflow: WiringOverflow::Cycle { closing: None },
        consumer: consumer.map(str::to_owned),
    }
}

const SOURCE: &str = "app.greet();";
const BOUND: &str = "the trait bound `App: Clone` is not satisfied";
const METHOD_BOUNDS: &str =
    "the method `greet` exists for struct `App`, but its trait bounds were not satisfied";
const NO_METHOD: &str = "no method named `greet` found for struct `App` in the current scope";
const OVERFLOW: &str =
    "overflow evaluating the requirement `App: CanUseComponent<GreeterComponent>`";
const ADVICE: &str = "found the following associated functions; to be used as methods, functions must have a `self` parameter";
const WIRING_NOTE: &str = "`App: CanUseComponent<GreeterComponent>`";

/// An error of `code` with `message`, whose caret is the whole source.
fn error(code: ErrCode, message: impl Into<DiagMessage>, caret: Span) -> DiagInner {
    let mut diag = DiagInner::new(Level::Error, message);
    diag.code = Some(code);
    diag.span = MultiSpan::from_span(caret);
    diag
}

/// `diag` with a note for each text.
fn with_notes(mut diag: DiagInner, notes: &[&str]) -> DiagInner {
    diag.children.extend(notes.iter().map(|note| Subdiag {
        level: Sublevel::Note,
        messages: vec![(DiagMessage::from((*note).to_owned()), Style::NoStyle)],
        span: MultiSpan::new(),
    }));
    diag
}

/// The text of the main message of `diag`, then of each child.
fn texts(diag: &DiagInner) -> Vec<String> {
    let children = diag.children.iter().map(|child| &child.messages[0].0);
    std::iter::once(&diag.messages[0].0)
        .chain(children)
        .map(|message| message.as_str().unwrap_or_default().to_owned())
        .collect()
}

/// Run the step on the diagnostic that `build` makes for a caret, and give its result with the
/// diagnostic afterwards.
fn step(answers: &Answers, build: impl FnOnce(Span) -> DiagInner) -> (Resolution, DiagInner) {
    let mut result = None;
    with_source(SOURCE, |_, span| {
        let mut diag = build(span((0, 11)));
        let resolution = emitter().resolve_or_rewrite(Some(answers), &mut diag);
        result = Some((resolution, diag));
    });
    result.expect("the step ran")
}

// Concern: a search that starts while the compiler lowers a type asks for a query that is under
//   way, which ends the compilation, and one on an error that states no unmet requirement invents a
//   cause.
// Handled: the code and the message admit a diagnostic before anything is asked.
// Property: the anchors are asked about an unmet requirement, and about the two errors that a call
//   of a data operation gives as well, which they are told. They are asked about nothing else.
#[test]
fn only_an_unmet_requirement_is_searched() {
    let probe_error = |message: DiagMessage, caret| {
        let mut diag = error(E0599, message, caret);
        for (name, value) in [("item_kind", "method"), ("item_ident", "finalize_build")] {
            let value = DiagArgValue::Str(value.into());
            diag.args.insert(name.into(), value);
        }
        diag
    };
    let unknown_method = |at| probe_error(DiagMessage::Inline("no method named".into()), at);
    let unknown_method_of_two_traits = |at| probe_error(NO_METHOD.into(), at);
    let without_place = |caret| {
        let mut diag = error(E0277, BOUND, caret);
        diag.span = MultiSpan::new();
        diag
    };
    let cases: [(&str, Build<'_>, Option<bool>); 11] = [
        ("a bound", &|at| error(E0277, BOUND, at), Some(false)),
        (
            "a projection",
            &|at| error(E0271, "type mismatch", at),
            Some(false),
        ),
        (
            "the bounds of a method",
            &|at| error(E0599, METHOD_BOUNDS, at),
            Some(false),
        ),
        (
            "an argument",
            &|at| error(E0308, "mismatched types", at),
            Some(true),
        ),
        ("an unknown method", &unknown_method, Some(true)),
        (
            "an unknown method that several traits declare",
            &unknown_method_of_two_traits,
            Some(true),
        ),
        (
            "the text of an unknown method alone",
            &|at| error(E0599, NO_METHOD, at),
            None,
        ),
        (
            "an unknown variant",
            &|at| error(E0599, "no variant named `Square`", at),
            None,
        ),
        (
            "a conflict",
            &|at| error(E0119, "conflicting implementations", at),
            None,
        ),
        (
            "a question mark",
            &|at| {
                error(
                    E0277,
                    "the `?` operator can only be applied to values that implement `Try`",
                    at,
                )
            },
            None,
        ),
        ("no place", &without_place, None),
    ];
    for (what, build, asked) in cases {
        let answers = Answers::default();
        let _ = step(&answers, build);
        assert_eq!(*answers.asked.borrow(), Vec::from_iter(asked), "{what}");
    }
}

// Property: a failure that the anchors resolve gives its class as the header, at the caret alone,
//   in place of the compiler's message, labels, and notes.
#[test]
fn a_resolved_failure_replaces_the_message() {
    let answers = Answers {
        resolves: true,
        ..Answers::default()
    };
    let caret = Cell::new(None);
    let (resolution, diag) = step(&answers, |at| {
        caret.set(Some(at));
        let mut diag = with_notes(error(E0277, BOUND, at), &[WIRING_NOTE]);
        diag.span.push_span_label(at, "unsatisfied trait bound");
        diag.span
            .push_span_label(at.shrink_to_lo(), "required by this call");
        diag
    });
    let Resolution::Resolved(failure) = resolution else {
        panic!("the anchors resolved the failure");
    };
    assert_eq!(failure.resolved.context, "App");
    let texts = texts(&diag);
    assert!(texts[0].starts_with("[CGP-E001] "), "{texts:?}");
    assert!(!texts.iter().any(|text| text == WIRING_NOTE), "{texts:?}");
    assert_eq!(diag.span.primary_spans(), caret.get().as_slice());
    assert_eq!(diag.span.span_labels_raw().len(), 0, "{:?}", diag.span);
}

// Property: a failure on the marker that a reported impl lacks is dropped, exactly when the anchors
//   find no cause for it. One on another marker is reworded.
// Concern: the provider may also need something that the context lacks, which the macro does not
//   give. Dropping that failure would leave this mistake without any error.
// Handled: the anchors are asked first.
#[test]
fn a_failure_behind_a_missing_macro_is_dropped_without_a_cause_of_its_own() {
    let missing = || MissingMarkerImpl {
        bound: "GreetWith<T>: IsProviderFor<GreeterComponent, C>".to_owned(),
        params: vec!["C".to_owned(), "T".to_owned()],
    };
    const BEHIND: &str = "the trait bound `GreetWith<u8>: IsProviderFor<GreeterComponent, App>` \
                          is not satisfied";
    const OTHER: &str = "the trait bound `SayBye: IsProviderFor<GreeterComponent, App>` is not \
                         satisfied";
    for (message, code, resolves, drops) in [
        (BEHIND, E0277, false, true),
        (BEHIND, E0277, true, false),
        (BEHIND, E0271, false, false),
        (OTHER, E0277, false, false),
    ] {
        let answers = Answers {
            resolves,
            ..Answers::default()
        };
        with_source(SOURCE, |_, span| {
            let mut emitter = emitter();
            emitter.missing_marker_impls.push(missing());
            let mut diag = error(code, message, span((0, 11)));
            let resolution = emitter.resolve_or_rewrite(Some(&answers), &mut diag);
            let is_dropped = matches!(resolution, Resolution::Drop);
            assert_eq!(is_dropped, drops, "{message} {code}, resolves: {resolves}");
        });
        assert_eq!(answers.asked.borrow().len(), 1, "the anchors are asked");
    }
}

// Property: without a compiler handle, a diagnostic is not searched, and its wiring terms are
//   reworded all the same.
#[test]
fn the_wiring_terms_are_reworded_without_the_compiler() {
    let bound =
        "the trait bound `GreetHello: IsProviderFor<GreeterComponent, App>` is not satisfied";
    with_source(SOURCE, |_, span| {
        let mut diag = error(E0277, bound, span((0, 11)));
        let resolution = emitter().resolve_or_rewrite(None::<&Answers>, &mut diag);
        assert!(matches!(
            resolution,
            Resolution::Declined { rewritten: true }
        ));
        assert!(texts(&diag)[0].starts_with("[CGP-E002] "), "{diag:?}");
    });
}

// Property: the advice on the call syntax goes from a method's failed bounds that mention the
//   wiring, which nothing resolved, and stays on any other method.
#[test]
fn wrong_advice_on_a_wired_method_is_dropped() {
    for (note, kept) in [(WIRING_NOTE, false), ("`App: Clone`", true)] {
        let (_, diag) = step(&Answers::default(), |at| {
            with_notes(error(E0599, METHOD_BOUNDS, at), &[note, ADVICE])
        });
        let found = texts(&diag).iter().any(|text| text == ADVICE);
        assert_eq!(found, kept, "{note}");
    }
}

// Property: a method error that nothing resolved loses rustc's suggestion of a call without the
//   value exactly when the call leaves the context out, whichever of the two messages it has, and
//   it keeps the notes. An error of another code keeps the suggestion.
#[test]
fn a_suggested_call_without_the_context_is_dropped() {
    const CANDIDATE: &str = "the candidate is defined in the trait `Greeter`";
    for (code, message, leaves_out_context, kept) in [
        (E0599, METHOD_BOUNDS, true, false),
        (E0599, NO_METHOD, true, false),
        (E0599, NO_METHOD, false, true),
        (E0277, BOUND, true, true),
    ] {
        let answers = Answers {
            leaves_out_context,
            ..Answers::default()
        };
        let (_, diag) = step(&answers, |at| {
            let mut diag = with_notes(error(code, message, at), &[CANDIDATE]);
            diag.children[0].span = MultiSpan::from_span(at);
            let advice = "use associated function syntax instead".to_owned();
            push_suggestion(
                &mut diag,
                advice,
                vec![(at, "App::greet()".to_owned())],
                true,
            );
            diag
        });
        let Suggestions::Enabled(suggestions) = &diag.suggestions else {
            panic!("the suggestions stay enabled");
        };
        let case = format!("{message}, {leaves_out_context}");
        assert_eq!(!suggestions.is_empty(), kept, "{case}");
        assert!(texts(&diag).iter().any(|text| text == CANDIDATE), "{case}");
    }
}

// Property: an overflow whose lookup of a consumer trait never ends gets a header and a help on it,
//   and loses the note on a generated check trait and the advice to raise the limit. The trait of
//   the header is that of the explanation, and the context is that of the message. An endless
//   lookup of another trait keeps its message and its notes. An overflow that follows from an error
//   is dropped. One that is not explained stays as the compiler built it, also where its message
//   names a component.
#[test]
fn an_overflow_is_reworded_only_with_its_reason() {
    let check = "required by a bound in `__CheckApp`";
    let limit = "consider increasing the recursion limit by adding a `#![recursion_limit = \"256\"]` attribute to your crate";
    let build = |at| with_notes(error(E0275, OVERFLOW, at), &[check, limit, "another note"]);

    let answers = Answers {
        overflow: Some(|| endless(Some("shop::CanGreet<u8>"))),
        ..Answers::default()
    };
    let (resolution, diag) = step(&answers, build);
    assert!(matches!(
        resolution,
        Resolution::Declined { rewritten: true }
    ));
    let reworded = texts(&diag);
    let header =
        "[CGP-E020] the wiring for the consumer trait `shop::CanGreet<u8>` on context `App` ";
    assert!(reworded[0].starts_with(header), "{reworded:?}");
    assert_eq!(reworded.len(), 3, "{reworded:?}");
    assert_eq!(reworded[1], "another note");

    let answers = Answers {
        overflow: Some(|| endless(None)),
        ..Answers::default()
    };
    let (resolution, diag) = step(&answers, build);
    assert!(matches!(resolution, Resolution::Declined { .. }));
    assert_eq!(texts(&diag), [OVERFLOW, check, limit, "another note"]);

    let answers = Answers {
        overflow: Some(|| OverflowExplanation::FollowsFromError),
        ..Answers::default()
    };
    let (resolution, _) = step(&answers, build);
    assert!(matches!(resolution, Resolution::Drop));

    let (resolution, diag) = step(&Answers::default(), build);
    assert!(matches!(
        resolution,
        Resolution::Declined { rewritten: false }
    ));
    assert_eq!(texts(&diag), [OVERFLOW, check, limit, "another note"]);
}

// Property: the record of names drops an overflow on a recorded requirement exactly when the walk
//   gives no reason for it. A lookup that never ends keeps its error, whatever trait it is of, and
//   one that follows from an error is dropped without the record. Without a compiler handle, the
//   record alone decides. An error of another code with the same text is not dropped.
// Concern: a context that wires a component twice, to a wrong name and to a cycle, would lose the
//   cycle, since the record knows the first entry alone.
// Handled: the walk is asked first.
#[test]
fn the_record_of_names_decides_only_without_a_reason() {
    let reasons: [(&str, Option<Explains>, [bool; 2]); 4] = [
        ("no reason", None, [false, true]),
        ("a cycle", Some(|| endless(Some("CanGreet"))), [false; 2]),
        (
            "a cycle of another trait",
            Some(|| endless(None)),
            [false; 2],
        ),
        (
            "an error",
            Some(|| OverflowExplanation::FollowsFromError),
            [true; 2],
        ),
    ];
    for (reason, overflow, dropped) in reasons {
        for (is_recorded, dropped) in [false, true].into_iter().zip(dropped) {
            for code in [E0275, E0119] {
                let answers = Answers {
                    overflow,
                    ..Answers::default()
                };
                let mut emitter = emitter();
                if is_recorded {
                    emitter.unprovable.push(UnprovableRequirement {
                        context: UnprovableContext::Exactly("App".to_owned()),
                        required: "CanUseComponent<GreeterComponent".to_owned(),
                    });
                }
                with_source(SOURCE, |_, span| {
                    let mut diag = error(code, OVERFLOW, span((0, 11)));
                    let resolution = emitter.resolve_or_rewrite(Some(&answers), &mut diag);
                    let is_dropped = matches!(resolution, Resolution::Drop);
                    let expected = dropped && code == E0275;
                    assert_eq!(is_dropped, expected, "{code}, {reason}, {is_recorded}");

                    let mut diag = error(code, OVERFLOW, span((0, 11)));
                    let resolution = emitter.resolve_or_rewrite(None::<&Answers>, &mut diag);
                    let is_dropped = matches!(resolution, Resolution::Drop);
                    let expected = is_recorded && code == E0275;
                    assert_eq!(is_dropped, expected, "{code}, no handle, {is_recorded}");
                });
            }
        }
    }
}
