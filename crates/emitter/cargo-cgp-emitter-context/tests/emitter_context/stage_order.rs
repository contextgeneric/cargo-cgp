//! Tests for the order of the stages in the emitter's wiring, over programs that the compiler
//! reads.
//!
//! Each test but one has a diagnostic that two stages claim, which it shows by running each of them
//! alone. The whole list then has to give the claim of the one that comes first there. The one has
//! a diagnostic that the first stage leaves to the second. The diagnostics are built by hand, with
//! what the two stages read, in the words of the compiler.

use std::io;

use cargo_cgp_body_mistakes::WrapForeignErrorStage;
use cargo_cgp_check_tables::CheckOfNonComponentStage;
use cargo_cgp_claim::Claim;
use cargo_cgp_emitter_context::JsonCgpEmitter;
use cargo_cgp_module_types::ModuleTypeNotOpenStage;
use cargo_cgp_rustc_testing::{last_place_of, place_of, with_expanded_tcx};
use cargo_cgp_stage::{CanRunStage, HasReshapeType, Stage};
use cargo_cgp_trait_misuse::{CgpImplMisuseStage, ReportMacrolessProvider};
use cargo_cgp_undeclared_traits::{MissingUseProviderStage, UndeclaredTraitStage};
use cargo_cgp_wiring_names::{
    ConsumerTraitAsKeyStage, DerivedComponentNameStage, StatementOnOtherKeyStage,
};
use rustc_errors::codes::{E0107, E0207, E0277, E0308, E0599, E0782};
use rustc_errors::emitter::{ColorConfig, HumanReadableErrorType};
use rustc_errors::json::JsonEmitter;
use rustc_errors::{
    DiagArgValue, DiagInner, DiagMessage, ErrCode, Level, MultiSpan, Style, Subdiag, Sublevel,
};
use rustc_middle::ty::TyCtxt;
use rustc_span::Span;

/// The error `code` with `message` at `caret`.
fn error(code: ErrCode, message: &str, caret: Span) -> DiagInner {
    let mut diag = DiagInner::new(Level::Error, message.to_owned());
    diag.code = Some(code);
    diag.span = MultiSpan::from_span(caret);
    diag
}

/// `diag` with a child of `level` that reads `text`.
fn with_child(mut diag: DiagInner, level: Sublevel, text: &str) -> DiagInner {
    diag.children.push(Subdiag {
        level,
        messages: vec![(DiagMessage::from(text.to_owned()), Style::NoStyle)],
        span: MultiSpan::new(),
    });
    diag
}

/// An emitter that has seen nothing, and that writes nowhere.
fn new_emitter() -> JsonCgpEmitter {
    let inner = JsonEmitter::new(
        Box::new(io::sink()),
        None,
        false,
        HumanReadableErrorType {
            short: false,
            unicode: false,
            no_graphics: false,
        },
        ColorConfig::Never,
    );
    JsonCgpEmitter::new(inner, None, "https://example.com")
}

/// What a claim does: the code in the new header, or `dropped`.
fn outcome(claim: Claim<<JsonCgpEmitter as HasReshapeType>::Reshape>) -> String {
    match claim {
        Claim::Drop => "dropped".to_owned(),
        Claim::Take(reshape) => {
            let (code, _) = reshape.plan.header.split_once(' ').expect("a coded header");
            code.to_owned()
        }
    }
}

/// What the stage `S` alone does with `diag`, after it has collected from `queued`.
fn claim_of<'tcx, S>(tcx: TyCtxt<'tcx>, queued: &[DiagInner], diag: &DiagInner) -> Option<String>
where
    S: Stage<JsonCgpEmitter, TyCtxt<'tcx>>,
{
    let mut emitter = new_emitter();
    for queued in queued {
        S::collect_stage(&mut emitter, Some(tcx), queued);
    }
    S::run_stage(&mut emitter, Some(tcx), diag).map(outcome)
}

/// What the emitter's whole list does with `diag`, after it has collected from `queued`.
fn claim_of_list<'tcx>(
    tcx: TyCtxt<'tcx>,
    queued: &[DiagInner],
    diag: &DiagInner,
) -> Option<String> {
    let mut emitter = new_emitter();
    for queued in queued {
        emitter.collect_stage(Some(tcx), queued);
    }
    emitter.run_stage(Some(tcx), diag).map(outcome)
}

/// Assert that `First` alone gives `first` for `diag`, and `Second` alone `second`, and that the
/// emitter's whole list gives `first`. `queued` are the errors that the collect pass has seen.
fn check_order<'tcx, First, Second>(
    tcx: TyCtxt<'tcx>,
    queued: &[DiagInner],
    diag: &DiagInner,
    first: &str,
    second: &str,
) where
    First: Stage<JsonCgpEmitter, TyCtxt<'tcx>>,
    Second: Stage<JsonCgpEmitter, TyCtxt<'tcx>>,
{
    let alone = claim_of::<First>(tcx, queued, diag);
    assert_eq!(alone.as_deref(), Some(first), "the first stage alone");
    let alone = claim_of::<Second>(tcx, queued, diag);
    assert_eq!(alone.as_deref(), Some(second), "the second stage alone");
    let claim = claim_of_list(tcx, queued, diag);
    assert_eq!(claim.as_deref(), Some(first), "the whole list");
}

/// The `E0107` of the header that names the consumer trait `name`, from which the stage of a
/// misused `#[cgp_impl]` learns of the mistake.
fn wrong_header(tcx: TyCtxt<'_>, source: &str, name: &str) -> DiagInner {
    error(
        E0107,
        "trait takes 0 generic arguments but 1 generic argument was supplied",
        last_place_of(tcx, source, name),
    )
}

// Property: an error in an impl whose `#[cgp_impl]` header names the consumer trait is dropped as a
//   consequence of the header, also where a later stage would report a wrong `.wrap_error()`.
#[test]
fn a_wrong_header_comes_before_a_wrapped_foreign_error() {
    let source = r#"
use cgp::prelude::*;

#[cgp_component(PortParser)]
#[use_type(HasErrorType.Error)]
pub trait CanParsePort {
    fn parse_port(&self, raw: &str) -> Result<u16, Error>;
}

#[cgp_impl(new ParseDecimalPort)]
#[handle_error]
impl CanParsePort {
    fn parse_port(&self, raw: &str) -> Result<u16, Error> {
        raw.parse::<u16>().wrap_error("parsing {raw}")
    }
}
"#;
    with_expanded_tcx(source, |tcx| {
        let mismatch = with_child(
            error(
                E0308,
                "mismatched types",
                place_of(tcx, source, "wrap_error"),
            ),
            Sublevel::Note,
            "expected associated type `<__Context__ as cgp::prelude::HasErrorType>::Error`\n\
             \x20           found struct `ParseIntError`",
        );
        check_order::<CgpImplMisuseStage, WrapForeignErrorStage>(
            tcx,
            &[wrong_header(tcx, source, "CanParsePort")],
            &mismatch,
            "dropped",
            "[CGP-E082]",
        );
    });
}

// Property: an error in an impl whose `#[cgp_impl]` header names the consumer trait is dropped as a
//   consequence of the header, also where a later stage would report a module type that is not
//   open.
#[test]
fn a_wrong_header_comes_before_a_module_type_that_is_not_open() {
    let source = r#"
use cgp::prelude::*;

#[cgp_type]
pub trait HasNameType {
    type Name;
}

#[cgp_module(HasShapeTypes)]
#[use_type(HasNameType.Name)]
pub mod shape_types {
    use super::HasNameType;

    pub struct Color {
        pub name: Name,
    }
}

#[cgp_component(ColorPicker)]
#[use_type(HasShapeTypes.Color)]
pub trait CanPickColor {
    fn pick_color(&self) -> Color;
}

#[cgp_impl(new PickFirst)]
#[use_type(HasShapeTypes.{open Color})]
impl CanPickColor {
    fn pick_color(&self) -> Color {
        todo!("a color")
    }
}
"#;
    with_expanded_tcx(source, |tcx| {
        let mismatch = with_child(
            error(
                E0308,
                "mismatched types",
                place_of(tcx, source, "todo!(\"a color\")"),
            ),
            Sublevel::Note,
            "expected associated type `<__Context__ as shape_types::HasShapeTypes>::Color`\n\
             \x20             found struct `shape_types::shape_types_types::Color<<__Context__ as HasNameType>::Name>`",
        );
        check_order::<CgpImplMisuseStage, ModuleTypeNotOpenStage>(
            tcx,
            &[wrong_header(tcx, source, "CanPickColor")],
            &mismatch,
            "dropped",
            "[CGP-E073]",
        );
    });
}

// Property: a `#[default_impl]` of a generic impl is reported beside a header that names the
//   consumer trait, since the mistake stays once the header is right.
// Concern: a wrong header causes an `E0207` too, which its stage drops.
// Handled: the header's own one is at the attribute, and this one is at the author's parameter.
#[test]
fn a_wrong_header_leaves_a_generic_default_impl_to_its_stage() {
    let source = r#"
use core::fmt::Display;

use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

#[cgp_component(ShowImpl)]
pub trait CanShow<T> {
    fn show(&self, value: &T) -> String;
}

#[cgp_impl(new ShowWithDisplay)]
#[default_impl(String in DefaultImpls1<ShowImplComponent>)]
impl<T: Display> CanShow<T> {
    fn show(&self, value: &T) -> String {
        format!("{value}")
    }
}
"#;
    with_expanded_tcx(source, |tcx| {
        let param =
            place_of(tcx, source, "T: Display").with_hi(place_of(tcx, source, ": Display").lo());
        let unconstrained = error(
            E0207,
            "the type parameter `T` is not constrained by the impl trait, self type, or predicates",
            param,
        );
        let queued = [wrong_header(tcx, source, "CanShow")];
        let of_header = claim_of::<CgpImplMisuseStage>(tcx, &queued, &unconstrained);
        assert_eq!(of_header, None, "the stage of the header alone");
        let of_list = claim_of_list(tcx, &queued, &unconstrained);
        assert_eq!(of_list.as_deref(), Some("[CGP-E018]"), "the whole list");
    });
}

// Property: the error on a provider whose header derives another struct's name is about the
//   header, and not about a missing `#[cgp_provider]`, which leaves the same bound unmet.
#[test]
fn a_header_that_derives_another_struct_comes_before_a_missing_macro() {
    let source = r#"
use cgp::prelude::*;

#[cgp_component {
    name: AreaKey<Shape>,
    provider: AreaCalculator,
}]
pub trait CanCalculateArea<Shape> {
    fn area(&self, shape: &Shape) -> f64;
}

pub struct AreaCalculatorComponent;

pub struct Square {
    pub side: f64,
}

pub struct ByWidth;

#[cgp_provider]
impl<Context> AreaCalculator<Context, Square> for ByWidth {
    fn area(_context: &Context, shape: &Square) -> f64 {
        shape.side * shape.side
    }
}
"#;
    with_expanded_tcx(source, |tcx| {
        let unmarked = error(
            E0277,
            "the trait bound `ByWidth: IsProviderFor<AreaKey<Square>, Context, Square>` is \
             not satisfied",
            last_place_of(tcx, source, "ByWidth"),
        );
        check_order::<DerivedComponentNameStage, ReportMacrolessProvider>(
            tcx,
            &[],
            &unmarked,
            "[CGP-E070]",
            "[CGP-E039]",
        );
    });
}

// Concern: one macro of the program can write a call on the context and one on an inner provider at
//   one place. The stage of an inner provider does not read which type the error is on, so it
//   would report the inner provider for both errors.
// Handled: the stage of an undeclared trait reads the type, and claims the error on the context.
// Property: an error on a call of the context is about the context, whatever stands beside it.
#[test]
fn an_undeclared_trait_comes_before_a_missing_inner_provider() {
    let source = r#"
use cgp::prelude::*;

macro_rules! both {
    ($first:ident, $second:ident, $method:ident) => {
        $first::$method() + $second::$method()
    };
}

#[cgp_component(Weigher)]
pub trait CanWeigh {
    fn weigh() -> u64;
}

#[cgp_component(Summer)]
pub trait CanSum {
    fn sum(&self) -> u64;
}

#[cgp_impl(new SumBoth<Inner>)]
impl<Inner> Summer {
    fn sum(&self) -> u64 {
        both!(Self, Inner, weigh)
    }
}
"#;
    with_expanded_tcx(source, |tcx| {
        let mut unbounded = with_child(
            error(
                E0599,
                "no associated function or constant named `weigh` found for type parameter `__Context__`",
                last_place_of(tcx, source, "weigh"),
            ),
            Sublevel::Help,
            "items from traits can only be used if the type parameter is bounded by the trait",
        );
        unbounded
            .args
            .insert("ty".into(), DiagArgValue::Str("__Context__".into()));
        check_order::<UndeclaredTraitStage, MissingUseProviderStage>(
            tcx,
            &[],
            &unbounded,
            "[CGP-E030]",
            "[CGP-E031]",
        );
    });
}

// Property: a consumer trait in a `type` statement is reported as no key of an abstract type, and
//   not as a wiring key, whose report names the full key in place of the short name.
#[test]
fn a_trait_in_a_type_statement_comes_before_a_consumer_trait_as_a_key() {
    let source = r#"
use cgp::prelude::*;

pub struct App;

delegate_components! {
    App {
        type HasErrorType = String;
    }
}
"#;
    with_expanded_tcx(source, |tcx| {
        let not_a_type = error(
            E0782,
            "expected a type, found a trait",
            place_of(tcx, source, "HasErrorType"),
        );
        check_order::<StatementOnOtherKeyStage, ConsumerTraitAsKeyStage>(
            tcx,
            &[],
            &not_a_type,
            "[CGP-E063]",
            "[CGP-E040]",
        );
    });
}

// Property: in `delegate_and_check_components!`, the error on a wrong key of a `type` statement is
//   about the statement, and the error of the key's check is dropped.
// Concern: both errors are at the key, and the stage of a check that names no component takes
//   every `E0277` at a check.
// Handled: the stage of the statement comes first, and tells the two by the message.
#[test]
fn a_wrong_key_of_a_type_statement_comes_before_its_check() {
    let source = r#"
use cgp::prelude::*;

pub struct Label;

pub struct App;

delegate_and_check_components! {
    App {
        type Label = String;
    }
}
"#;
    with_expanded_tcx(source, |tcx| {
        let key = last_place_of(tcx, source, "Label");
        for (message, expected) in [
            ("`Label` is not the key of an abstract type", "[CGP-E063]"),
            (
                "the trait bound `App: CanUseComponent<Label>` is not satisfied",
                "dropped",
            ),
        ] {
            check_order::<StatementOnOtherKeyStage, CheckOfNonComponentStage>(
                tcx,
                &[],
                &error(E0277, message, key),
                expected,
                "[CGP-E062]",
            );
        }
    });
}
