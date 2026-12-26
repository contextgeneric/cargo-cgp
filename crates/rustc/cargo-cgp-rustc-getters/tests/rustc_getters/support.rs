//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_facts::{
    DefIdTypeProviderComponent, ItemNamerComponent, SpanTypeProviderComponent,
    TyTypeProviderComponent,
};
use cargo_cgp_getters::{
    CopiedReturnListerComponent, MethodParamListerComponent, ReturnCopyCheckerComponent,
};
use cargo_cgp_rustc_getters::{AskSolverForReturn, ReadCopyCallsFromHir, ReadParamsOfSignature};
use cargo_cgp_rustc_handle::NameItemByDefId;
use cargo_cgp_rustc_testing::{with_resolved_tcx, with_tcx};
use cgp::prelude::*;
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
        CopiedReturnListerComponent: ReadCopyCallsFromHir,
        ReturnCopyCheckerComponent: AskSolverForReturn,
        MethodParamListerComponent: ReadParamsOfSignature,
        ItemNamerComponent: NameItemByDefId,
    }
}

/// Compile `items` and run `check` with the compiler's context and the whole source.
pub fn with_items(items: &str, check: impl for<'tcx> FnOnce(ReaderCx<'tcx>, &str) + Send) {
    let source = format!("use cgp::prelude::*;\n{items}\n");
    with_tcx(&source, |tcx| check(ReaderCx { tcx }, &source));
}

/// Compile `items`, whose names resolve and whose types may not fit, and run `check` as
/// [`with_items`] does.
pub fn with_unchecked_items(
    items: &str,
    check: impl for<'tcx> FnOnce(ReaderCx<'tcx>, &str) + Send,
) {
    let source = format!("use cgp::prelude::*;\n{items}\n");
    with_resolved_tcx(&source, |tcx| check(ReaderCx { tcx }, &source));
}
