//! A context over the shipped leaf, which merges causes and renders notes as the emitter's do.

use cargo_cgp_cause::{
    CanMergeCauses as _, Cause, CauseDescriberComponent, CauseGrouperComponent,
    CauseHelperComponent, CauseReconcilerComponent, Causes, DataStateRecognizerComponent,
    FixClearerComponent, LeafTypeProviderComponent, UnimplementedProviderRecognizerComponent,
};
use cargo_cgp_diagnosis_plan::FailureClassWorderComponent;
use cargo_cgp_leaf::{Leaf, RealLeaf};
use cargo_cgp_postprocess::{HasAmbiguousNames, MessageCxBuilder, MessageCxBuilderComponent};
use cargo_cgp_strip_paths::AmbiguousNames;
use cargo_cgp_text_pass::{EachPass, Origin, TextPassComponent};
use cargo_cgp_wording_wiring::SharedWordings;
use cgp::core::field::types::Nil;
use cgp::prelude::*;

/// The context.
pub struct LeafCx;

/// The context of one diagnostic's messages, in a crate without ambiguous names.
#[derive(HasField)]
pub struct MessageCx {
    origin: Origin,
    ambiguous: AmbiguousNames,
}

impl HasAmbiguousNames for MessageCx {
    fn ambiguous_names(&self) -> &AmbiguousNames {
        &self.ambiguous
    }
}

/// Builds a [`MessageCx`].
#[cgp_impl(new BuildMessageCx)]
impl<'a> MessageCxBuilder<'a> {
    type MessageCx = MessageCx;

    fn message_cx(&'a self, origin: Origin, _has_field_impls: bool) -> MessageCx {
        MessageCx {
            origin,
            ambiguous: AmbiguousNames::default(),
        }
    }
}

// The blocks of the tests hold no encoding of CGP, so no pass has to resugar one.
delegate_components! {
    MessageCx {
        TextPassComponent: EachPass<Nil>,
    }
}

delegate_components! {
    LeafCx {
        MessageCxBuilderComponent: BuildMessageCx,
        LeafTypeProviderComponent: UseType<Leaf>,
        [
            CauseDescriberComponent,
            CauseGrouperComponent,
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
