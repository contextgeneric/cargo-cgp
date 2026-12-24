//! A context over the shipped leaf, which merges causes, renders notes, and post-processes them as
//! the emitter's do.

use cargo_cgp_cause::{
    CanMergeCauses as _, Cause, CauseDescriberComponent, CauseHelperComponent,
    CauseReconcilerComponent, Causes, DataStateRecognizerComponent, FixClearerComponent,
    LeafTypeProviderComponent, UnimplementedProviderRecognizerComponent,
};
use cargo_cgp_diagnosis_plan::FailureClassWorderComponent;
use cargo_cgp_driver::emitter::EMPTY_AMBIGUOUS_NAMES;
use cargo_cgp_driver::emitter_context::MessageCx;
use cargo_cgp_error_processing::SharedWordings;
use cargo_cgp_leaf::{Leaf, RealLeaf};
use cargo_cgp_postprocess::{MessageCxBuilder, MessageCxBuilderComponent};
use cargo_cgp_text_pass::Origin;
use cgp::prelude::*;

/// The context.
pub struct LeafCx;

/// Builds the context of a message in a crate without ambiguous names.
#[cgp_impl(new WithoutAmbiguousNames)]
impl<'a> MessageCxBuilder<'a> {
    type MessageCx = MessageCx<'a>;

    fn message_cx(&'a self, origin: Origin, has_field_impls: bool) -> MessageCx<'a> {
        MessageCx {
            origin,
            has_field_impls,
            ambiguous: &EMPTY_AMBIGUOUS_NAMES,
        }
    }
}

delegate_components! {
    LeafCx {
        MessageCxBuilderComponent: WithoutAmbiguousNames,
        LeafTypeProviderComponent: UseType<Leaf>,
        [
            CauseDescriberComponent,
            CauseHelperComponent,
            CauseReconcilerComponent,
            DataStateRecognizerComponent,
            FailureClassWorderComponent,
            FixClearerComponent,
            UnimplementedProviderRecognizerComponent,
        ]: SharedWordings,
    }
}

/// `causes` folded into one set, one at a time.
pub fn causes_of(causes: impl IntoIterator<Item = Cause<RealLeaf>>) -> Causes<RealLeaf> {
    let mut merged = Causes::<RealLeaf>::default();
    for cause in causes {
        LeafCx.add_cause(&mut merged, cause);
    }
    merged
}
