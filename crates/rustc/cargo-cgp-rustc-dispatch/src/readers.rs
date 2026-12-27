//! The readers of this crate as one provider.

use cargo_cgp_dispatch::{
    AutoDispatchRecognizerComponent, FirstPayloadReaderComponent, LocalPayloadRecognizerComponent,
    PayloadImplFinderComponent, UseContextRecognizerComponent, VariantCheckerComponent,
};
use cgp::prelude::*;

use crate::{
    LookUpImplsOfKind, ReadFirstPayload, ReadVariantNames, RecognizeByOrphanRule,
    RecognizeByWalkImpl, RecognizeUseContextByDefId,
};

/// Answers the questions that `cargo-cgp-dispatch` defines, each with a reader of this crate. A
/// context that joins `DefaultNamespace` wires it at the path `@cargo_cgp.dispatch`.
pub struct DispatchReaders;

delegate_components! {
    DispatchReaders {
        AutoDispatchRecognizerComponent: RecognizeByWalkImpl,
        UseContextRecognizerComponent: RecognizeUseContextByDefId,
        PayloadImplFinderComponent: LookUpImplsOfKind,
        VariantCheckerComponent: ReadVariantNames,
        LocalPayloadRecognizerComponent: RecognizeByOrphanRule,
        FirstPayloadReaderComponent: ReadFirstPayload,
    }
}
