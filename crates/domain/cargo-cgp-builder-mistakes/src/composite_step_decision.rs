//! Deciding which step a composite's body calls too early (`[CGP-E072]`).
//!
//! See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/builder-mistakes.md`.

use cargo_cgp_facts::{
    BodyCall, CanFindCallTraits, CanListBodyCalls, CanListBoundedTypes, CanNameBuilderStepMethod,
    CanPrintTyWithLifetimes, CanReadBuilderStep, HasBodyCallTypes, HasDefIdType, HasSpanType,
    HasTyType,
};
use cgp::prelude::*;

use crate::{CanListOutputTraits, CanRecognizeCompositeImpl, CompositeStepOutOfOrder};

/// The builder step that the call at `caret` runs before the step that produces its input, or
/// `None` when the call fails for another reason.
///
/// The `#[use_builder]` chain of a composite becomes the bounds of its impl:
/// `Self: BuildConfig<Output = WithConfig>` and `WithConfig: BuildDatabase<Output = Built>`. A call
/// of `build_database` on `self` then fails, and the bounds name the step whose output it needs.
///
/// When several calls share the caret, the last one decides, and it has to be in the impl of a
/// `#[cgp_builder]`. Each builder step with a method of the called name is then tried, in the order
/// of [`call_traits`](CanFindCallTraits::call_traits), and for each, every type that the impl
/// bounds by it, in the order of [`types_bounded_by`](CanListBoundedTypes::types_bounded_by). The
/// first such type that is the output of a builder step is the answer.
///
/// No step of a chain has `Self` as its output, so a step that the chain runs on `Self` is left. A
/// bound of the composite's own can name such an output, and the step is then reported on `Self`.
#[cgp_fn]
#[uses(
    CanListBodyCalls,
    CanRecognizeCompositeImpl,
    CanFindCallTraits,
    CanReadBuilderStep,
    CanListBoundedTypes,
    ProducerOf,
    CanPrintTyWithLifetimes
)]
#[use_type(HasSpanType.Span, HasBodyCallTypes.{open BodyCall})]
pub fn classify_composite_step_out_of_order(&self, caret: Span) -> Option<CompositeStepOutOfOrder> {
    let calls: Vec<BodyCall> = self.body_calls_at(caret);
    let call = calls.last()?;
    let impl_did = call.impl_did?;
    if !self.is_composite_impl(impl_did) {
        return None;
    }
    self.call_traits(&call.function)
        .into_iter()
        // A composite's own `where` clause may bound an output by a trait that is not a step. The
        // chain does not run that trait's method.
        .filter(|&(trait_did, _, _)| self.builder_step_marker(trait_did).is_some())
        .flat_map(|(trait_did, _, _)| self.types_bounded_by(impl_did, trait_did))
        .find_map(|input| {
            Some(CompositeStepOutOfOrder {
                step: call.function.clone(),
                producer: self.producer_of(impl_did, input)?,
                input: self.print_ty_with_lifetimes(input),
            })
        })
}

/// The method of the first builder step whose output the bounds of the impl `impl_did` name as
/// `input`, or `None` when no step gives it. A trait that gives it and is no step is passed.
#[cgp_fn]
#[uses(CanListOutputTraits, CanNameBuilderStepMethod)]
#[use_type(HasDefIdType.DefId, HasTyType.Ty)]
pub fn producer_of(&self, impl_did: DefId, input: Ty) -> Option<String> {
    self.output_traits(impl_did, input)
        .into_iter()
        .find_map(|trait_did| self.builder_step_method(trait_did))
}
