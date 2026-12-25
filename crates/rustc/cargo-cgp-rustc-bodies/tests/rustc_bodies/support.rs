//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_facts::{
    BodyCallListerComponent, CallTypeProviderComponent, DefIdTypeProviderComponent,
    ImplHeaderReaderComponent, ItemNamerComponent, SourceTextReaderComponent,
    SpanTypeProviderComponent, TyTypeProviderComponent,
};
use cargo_cgp_rustc_bodies::ReadCallsFromHir;
use cargo_cgp_rustc_handle::{NameItemByDefId, ReadSourceMap};
use cargo_cgp_rustc_impls::ReadImplTraitRef;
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
        BodyCallListerComponent: ReadCallsFromHir,
        ImplHeaderReaderComponent: ReadImplTraitRef,
        ItemNamerComponent: NameItemByDefId,
        SourceTextReaderComponent: ReadSourceMap,
    }
}

/// Compile `items` and run `check` with the compiler's context and the whole source.
pub fn with_items(items: &str, check: impl for<'tcx> FnOnce(ReaderCx<'tcx>, &str) + Send) {
    let source = format!("use cgp::prelude::*;\n{items}\n");
    with_tcx(&source, |tcx| check(ReaderCx { tcx }, &source));
}
