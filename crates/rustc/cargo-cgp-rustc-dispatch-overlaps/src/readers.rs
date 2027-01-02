//! The readers of this crate as one provider.

use cargo_cgp_dispatch_overlaps::{
    AutoDispatchImplRecognizerComponent, BuiltInTypeRecognizerComponent,
};
use cgp::prelude::*;

use crate::{ReadBuiltInKind, RecognizeAutoDispatchExpansion};

/// Answers the questions that `cargo-cgp-dispatch-overlaps` defines, each with a reader of this
/// crate. A context that joins `DefaultNamespace` wires it at the path
/// `@cargo_cgp.dispatch_overlaps`.
pub struct DispatchOverlapReaders;

delegate_components! {
    DispatchOverlapReaders {
        AutoDispatchImplRecognizerComponent: RecognizeAutoDispatchExpansion,
        BuiltInTypeRecognizerComponent: ReadBuiltInKind,
    }
}
