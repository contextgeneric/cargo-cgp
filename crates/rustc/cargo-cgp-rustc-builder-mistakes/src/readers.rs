//! The readers of this crate as one provider.

use cargo_cgp_builder_mistakes::{CompositeImplRecognizerComponent, OutputBoundListerComponent};
use cgp::prelude::*;

use crate::{ReadProjectionClauses, RecognizeBuilderExpansion};

/// Answers the questions that `cargo-cgp-builder-mistakes` defines, each with a reader of this
/// crate. A context that joins `DefaultNamespace` wires it at the path
/// `@cargo_cgp.builder_mistakes`.
pub struct BuilderMistakeReaders;

delegate_components! {
    BuilderMistakeReaders {
        CompositeImplRecognizerComponent: RecognizeBuilderExpansion,
        OutputBoundListerComponent: ReadProjectionClauses,
    }
}
