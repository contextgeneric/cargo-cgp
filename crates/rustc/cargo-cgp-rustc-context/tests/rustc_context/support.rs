//! A context over the shipped leaf, which merges causes and words them as the emitter's do.

use cargo_cgp_cause::{
    CauseDescriberComponent, CauseGrouperComponent, CauseHelperComponent, CauseReconcilerComponent,
    DataStateRecognizerComponent, FixClearerComponent, LeafTypeProviderComponent,
    UnimplementedProviderRecognizerComponent,
};
use cargo_cgp_diagnosis_plan::FailureClassWorderComponent;
use cargo_cgp_leaf::Leaf;
use cargo_cgp_wording_wiring::SharedWordings;
use cgp::prelude::*;

/// The context.
pub struct LeafCx;

delegate_components! {
    LeafCx {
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
