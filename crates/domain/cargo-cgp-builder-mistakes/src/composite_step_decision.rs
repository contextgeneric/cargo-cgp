//! Deciding which step a composite's body calls out of order (`[CGP-E072]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/builder-mistakes.md`.

use cargo_cgp_facts::{
    BodyCall, CanListBodyCalls, CanNameBuilderStepMethod, CanPrintTyWithLifetimes,
    CanReadImplHeader, HasBodyCallTypes, HasDefIdType, HasImplHeaderType, HasSpanType, HasTyType,
    ImplHeader,
};
use cgp::prelude::*;

use crate::{
    CanListOutputBounds, CanRecognizeCompositeImpl, ChainStep, CompositeStepOutOfOrder, StepPlace,
    has_run, step_before,
};

/// The builder step that the call at `caret` runs before the step that produces its input, or again
/// after it has run, or `None` when the call fails for another reason. `receiver` is the type that
/// the method is called on, as the compiler prints it.
///
/// The `#[use_builder]` chain of a composite becomes the bounds of its impl:
/// `Self: BuildConfig<Output = WithConfig>` and `WithConfig: BuildDatabase<Output = Built>`. A call
/// of `build_database` on `self` then fails, and the bounds name the step whose output it needs.
///
/// When several calls share the caret, the last one decides, and it has to be in the impl of a
/// `#[cgp_builder]`. The steps are followed from `receiver` on, as [`step_before`] says. A step
/// that no chain runs from there on is reported as repeated when the body [has run it](has_run),
/// and is left otherwise. A call through a type, as in `WithConfig::build_config(self)`, is never
/// repeated: the body can write the type without a value of it, so the type does not say what has
/// run. A bound of the composite's own that sets an output counts as a part of the chains.
#[cgp_fn]
#[uses(
    CanListBodyCalls,
    CanRecognizeCompositeImpl,
    CanReadImplHeader,
    ChainSteps,
    CanPrintTyWithLifetimes
)]
#[use_type(
    HasSpanType.Span,
    HasTyType.Ty,
    HasBodyCallTypes.{open BodyCall},
    HasImplHeaderType.{open ImplHeader},
)]
pub fn classify_composite_step_out_of_order(
    &self,
    caret: Span,
    receiver: &str,
) -> Option<CompositeStepOutOfOrder> {
    let calls: Vec<BodyCall> = self.body_calls_at(caret);
    let call = calls.last()?;
    let impl_did = call.impl_did?;
    if !self.is_composite_impl(impl_did) {
        return None;
    }
    let steps: Vec<ChainStep<Ty>> = self.chain_steps(impl_did);
    let header: ImplHeader = self.impl_header(impl_did);
    let context: Ty = header.self_type;
    // The compiler gives the receiver as text alone, while it still checks the body.
    let at = std::iter::once(context)
        .chain(steps.iter().map(|step| step.output))
        .find(|&ty| self.print_ty_with_lifetimes(ty) == receiver)?;
    let step = call.function.clone();
    let place = match step_before(&steps, context, at, &step) {
        Some(before) => StepPlace::Later {
            input: self.print_ty_with_lifetimes(before.output),
            producer: before.method.clone(),
        },
        None if call.qualifier.is_none() && has_run(&steps, context, at, &step) => {
            StepPlace::Earlier
        }
        None => return None,
    };
    Some(CompositeStepOutOfOrder { step, place })
}

/// The builder steps that the bounds of the impl `impl_did` run, in the order of
/// [`output_bounds`](CanListOutputBounds::output_bounds). A bound by a trait that is no step is
/// left out, and so is one that names no output.
#[cgp_fn]
#[uses(CanListOutputBounds, CanNameBuilderStepMethod)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub fn chain_steps(&self, impl_did: DefId) -> Vec<ChainStep<Ty>> {
    self.output_bounds(impl_did)
        .into_iter()
        .filter_map(|(trait_did, input, output)| {
            Some(ChainStep {
                method: self.builder_step_method(trait_did)?,
                input,
                output,
            })
        })
        .collect()
}
