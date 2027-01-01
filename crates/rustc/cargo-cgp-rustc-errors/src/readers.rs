//! The readers of this crate as one provider.

use cargo_cgp_errors::{
    FormatCheckerComponent, RaiserEntryReaderComponent, RaiserReaderComponent,
    TypeWithoutErrorFinderComponent, TypeWithoutKindFinderComponent,
};
use cgp::prelude::*;

use crate::{
    AskSolverForFormat, FollowErrorImpls, ReadKindBound, ReadRaiserDelegate, ReadRaiserObligation,
};

/// Answers the questions that `cargo-cgp-errors` defines, each with a reader of this crate. A
/// context that joins `DefaultNamespace` wires it at the path `@cargo_cgp.errors`.
pub struct ErrorReaders;

delegate_components! {
    ErrorReaders {
        TypeWithoutKindFinderComponent: ReadKindBound,
        TypeWithoutErrorFinderComponent: FollowErrorImpls,
        RaiserReaderComponent: ReadRaiserObligation,
        FormatCheckerComponent: AskSolverForFormat,
        RaiserEntryReaderComponent: ReadRaiserDelegate,
    }
}
