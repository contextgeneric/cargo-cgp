//! The readers of this crate as one provider.

use cargo_cgp_body_mistakes::{
    ErrorCallListerComponent, ErrorTraitRecognizerComponent, FormattingCheckerComponent,
    LifetimeNamerComponent, LogCallListerComponent, LogValueCheckerComponent,
    MatchedErrorReaderComponent, QuestionMarkListerComponent, RaisedSourceListerComponent,
    ReturnedErrorReaderComponent, WrittenAliasReaderComponent,
};
use cgp::prelude::*;

use crate::{
    AskSolverForFormatting, AskSolverForLogValue, NameErasedLifetimes, ReadAliasKind, ReadLogCalls,
    ReadMatchOfError, ReadQualifiedCalls, ReadRaiseClauses, ReadSignatureOutput,
    ReadTryDesugarings, RecognizeErrorTraitByCrate,
};

/// Answers the questions that `cargo-cgp-body-mistakes` defines, each with a reader of this crate.
/// A context that joins `DefaultNamespace` wires it at the path `@cargo_cgp.body_mistakes`.
pub struct BodyMistakeReaders;

delegate_components! {
    BodyMistakeReaders {
        QuestionMarkListerComponent: ReadTryDesugarings,
        ErrorCallListerComponent: ReadQualifiedCalls,
        MatchedErrorReaderComponent: ReadMatchOfError,
        ReturnedErrorReaderComponent: ReadSignatureOutput,
        ErrorTraitRecognizerComponent: RecognizeErrorTraitByCrate,
        RaisedSourceListerComponent: ReadRaiseClauses,
        LifetimeNamerComponent: NameErasedLifetimes,
        LogCallListerComponent: ReadLogCalls,
        LogValueCheckerComponent: AskSolverForLogValue,
        FormattingCheckerComponent: AskSolverForFormatting,
        WrittenAliasReaderComponent: ReadAliasKind,
    }
}
