//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_body_mistakes::{
    ErrorCallListerComponent, ErrorTraitRecognizerComponent, FormattingCheckerComponent,
    LifetimeNamerComponent, LogFieldListerComponent, LogKeyListerComponent,
    LogValueCheckerComponent, MatchedErrorReaderComponent, QuestionMarkListerComponent,
    RaisedSourceListerComponent, ReturnedErrorReaderComponent, WrittenAliasReaderComponent,
};
use cargo_cgp_facts::{
    CallTypeProviderComponent, DefIdTypeProviderComponent, ItemNamerComponent,
    SpanTypeProviderComponent, TyTypeProviderComponent,
};
use cargo_cgp_rustc_body_mistakes::{
    AskSolverForFormatting, AskSolverForLogValue, NameErasedLifetimes, ReadAliasKind,
    ReadLogKeyConsts, ReadLogValueCasts, ReadMatchOfError, ReadQualifiedCalls, ReadRaiseClauses,
    ReadSignatureOutput, ReadTryDesugarings, RecognizeErrorTraitByCrate,
};
use cargo_cgp_rustc_handle::NameItemByDefId;
pub use cargo_cgp_rustc_testing::trait_named;
use cargo_cgp_rustc_testing::with_tcx;
use cgp::prelude::*;
use rustc_hir::HirId;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::Span;
use rustc_span::def_id::DefId;

/// The compiler handle, as the context that the readers take it from.
#[derive(Clone, Copy, HasField)]
pub struct ReaderCx<'tcx> {
    /// The compiler handle.
    pub tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> ReaderCx<'tcx> {
        TyTypeProviderComponent: UseType<Ty<'tcx>>,
        DefIdTypeProviderComponent: UseType<DefId>,
        SpanTypeProviderComponent: UseType<Span>,
        CallTypeProviderComponent: UseType<HirId>,
        ErrorCallListerComponent: ReadQualifiedCalls,
        ErrorTraitRecognizerComponent: RecognizeErrorTraitByCrate,
        FormattingCheckerComponent: AskSolverForFormatting,
        ItemNamerComponent: NameItemByDefId,
        LogFieldListerComponent: ReadLogValueCasts,
        LogKeyListerComponent: ReadLogKeyConsts,
        LogValueCheckerComponent: AskSolverForLogValue,
        MatchedErrorReaderComponent: ReadMatchOfError,
        QuestionMarkListerComponent: ReadTryDesugarings,
        RaisedSourceListerComponent: ReadRaiseClauses,
        LifetimeNamerComponent: NameErasedLifetimes,
        ReturnedErrorReaderComponent: ReadSignatureOutput,
        WrittenAliasReaderComponent: ReadAliasKind,
    }
}

/// Compile `items` with `alias`, the rest of a `pub type` item that is named `Subject`, and run
/// `check` with the compiler's context, the type that the alias stands for, and the alias itself.
pub fn with_subject(
    items: &str,
    alias: &str,
    check: impl for<'tcx> FnOnce(ReaderCx<'tcx>, Ty<'tcx>, DefId) + Send,
) {
    cargo_cgp_rustc_testing::with_subject(items, alias, |tcx, ty, subject| {
        check(ReaderCx { tcx }, ty, subject);
    });
}

/// Compile `items` and run `check` with the compiler's context and the whole source.
pub fn with_items(items: &str, check: impl for<'tcx> FnOnce(ReaderCx<'tcx>, &str) + Send) {
    let source = format!("use cgp::prelude::*;\n{items}\n");
    with_tcx(&source, |tcx| check(ReaderCx { tcx }, &source));
}
