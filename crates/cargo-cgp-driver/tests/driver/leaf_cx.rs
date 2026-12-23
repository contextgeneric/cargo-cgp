//! A context over the shipped leaf, which merges causes and renders notes as the emitter's do.

use cargo_cgp_error_processing::{
    CanMergeCauses as _, Cause, CauseDescriberComponent, CauseHelperComponent,
    CauseReconcilerComponent, Causes, DataStateRecognizerComponent, FailureClassWorderComponent,
    FixClearerComponent, Leaf, LeafTypeProviderComponent, RealLeaf, SharedWordings,
    UnimplementedProviderRecognizerComponent,
};
use cgp::prelude::*;

/// The context.
pub struct LeafCx;

delegate_components! {
    LeafCx {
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
