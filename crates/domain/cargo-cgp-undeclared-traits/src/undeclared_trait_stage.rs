//! The stage for a trait that a CGP body calls without declaring it.

use cargo_cgp_claim::Claim;
use cargo_cgp_facts::HasSpanType;
use cargo_cgp_plan::CanPlanClass;
use cargo_cgp_signals::{is_method_bounds_text, is_unbounded_type_param_item_text};
use cargo_cgp_stage::{
    CanReadArgument, CanReadDiagnostic, CanReadSpans, CanSearchMessages, HasDiagnosticType,
    HasFactCx, HasReshapeType, ReshapeOf, Stage, StageComponent,
};
use cgp::prelude::*;

use crate::{ClassifyUndeclaredTrait, UndeclaredTrait};

/// Rewords the vague `E0599` a trait called in a `#[cgp_fn]`, `#[cgp_impl]`, or `#[cgp_module]`
/// body without `#[uses(…)]` produces, since its method cannot resolve on the generated
/// `__Context__`. The reshape names the trait and carries the `#[uses(…)]` fix, keeping the caret
/// on the call. Gated to the two `E0599` shapes a method call and a `Self::method(…)` call produce:
/// the method-bounds message, or, for the second, whose main message is a Fluent one, its help.
/// Either error names the type that the call is on, [`failing_receiver`](FailingReceiver), and a
/// call on another type than the context is left. [`ClassifyUndeclaredTrait`] confirms the rest
/// structurally. A call whose trait the impl declares under its provider trait is dropped, since
/// the `[CGP-E037]` on that bound states the mistake.
#[cgp_impl(new UndeclaredTraitStage)]
#[uses(
    CanReadDiagnostic,
    FailingReceiver,
    CanReadSpans,
    CanPlanClass<UndeclaredTrait>
)]
#[use_type(HasDiagnosticType.Diagnostic, HasSpanType.Span, HasReshapeType.Reshape)]
impl<Handle> Stage<Handle>
where
    Self: for<'a> HasFactCx<'a, Handle, FactCx: ClassifyUndeclaredTrait + HasSpanType<Span = Span>>,
{
    fn run_stage(&mut self, handle: Option<Handle>, diag: &Diagnostic) -> Option<Claim<Reshape>> {
        if Self::code(diag) != Some(599) {
            return None;
        }
        let receiver = behind_pointers(Self::failing_receiver(diag)?);
        let caret = Self::primary_span(diag)?;
        let spans = Self::all_spans(diag);
        let claim = self
            .fact_cx(handle?)
            .classify_undeclared_trait(caret, receiver, &spans)?;
        Some(claim.map(|undeclared| self.reshape_of(&undeclared)))
    }
}

/// The type that the failing call of `diag` is on, as rustc writes it, or `None` when `diag` has
/// neither shape of an undeclared trait's error. The main message of one is a plain string, and
/// that of the other a Fluent one, whose argument `ty` holds the type.
#[cgp_fn]
#[uses(CanReadDiagnostic, CanSearchMessages, CanReadArgument)]
#[use_type(HasDiagnosticType.Diagnostic)]
pub fn failing_receiver(diag: &Diagnostic) -> Option<&str> {
    match Self::main_message(diag).filter(|message| is_method_bounds_text(message)) {
        Some(message) => bounded_receiver_in_text(message),
        None if Self::has_text(diag, &is_unbounded_type_param_item_text) => {
            Self::argument(diag, "ty")
        }
        None => None,
    }
}

/// The type that a method-bounds message is about, `&App` in "the method `greet` exists for
/// reference `&App`, but its trait bounds were not satisfied", or `None` for any other message.
pub fn bounded_receiver_in_text(text: &str) -> Option<&str> {
    let (_, kind_and_type) = text.split_once("` exists for ")?;
    let (_, ty) = kind_and_type.split_once('`')?;
    let (ty, _) = ty.split_once("`, but its trait bounds")?;
    Some(ty)
}

/// The type that `ty` points to, through every reference and every `Box`, `Rc`, `Arc`, and `Pin`:
/// `App` for `&'a mut Arc<App>`. A method is looked up through these pointers, so a call on one can
/// need a trait of the type behind it. The pointers are known by their names.
pub fn behind_pointers(mut ty: &str) -> &str {
    loop {
        let behind = match ty.strip_prefix('&') {
            Some(referent) => {
                let without_lifetime = match referent.strip_prefix('\'') {
                    Some(lifetime) => lifetime.split_once(' ').map(|(_, rest)| rest),
                    None => Some(referent),
                };
                without_lifetime.map(|rest| rest.strip_prefix("mut ").unwrap_or(rest))
            }
            None => ["Box<", "Rc<", "Arc<", "Pin<"]
                .iter()
                .find_map(|pointer| ty.strip_prefix(pointer)?.strip_suffix('>')),
        };
        let Some(behind) = behind else {
            return ty;
        };
        ty = behind;
    }
}
