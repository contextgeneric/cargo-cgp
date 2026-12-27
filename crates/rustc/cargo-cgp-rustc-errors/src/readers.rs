//! The readers of this crate as one provider.

use cargo_cgp_errors::{
    FormatCheckerComponent, RaisedSourceReaderComponent, RaiserEntryReaderComponent,
};
use cgp::prelude::*;

use crate::{AskSolverForFormat, ReadRaiserDelegate, ReadRaiserObligation};

/// Answers the questions that `cargo-cgp-errors` defines, each with a reader of this crate. A
/// context that joins `DefaultNamespace` wires it at the path `@cargo_cgp.errors`.
pub struct ErrorReaders;

delegate_components! {
    ErrorReaders {
        RaisedSourceReaderComponent: ReadRaiserObligation,
        FormatCheckerComponent: AskSolverForFormat,
        RaiserEntryReaderComponent: ReadRaiserDelegate,
    }
}
