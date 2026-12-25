//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_facts::{
    BodyCallListerComponent, CallTypeProviderComponent, CanReadSourceText as _,
    DefIdTypeProviderComponent, ImplHeaderReaderComponent, ItemNamerComponent,
    SourceTextReaderComponent, SpanTypeProviderComponent, TyTypeProviderComponent,
};
use cargo_cgp_rustc_bodies::ReadCallsFromHir;
use cargo_cgp_rustc_handle::{NameItemByDefId, ReadSourceMap};
use cargo_cgp_rustc_impls::ReadImplTraitRef;
use cargo_cgp_rustc_testing::with_tcx;
use cgp::prelude::*;
use rustc_hir::HirId;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::def_id::DefId;
use rustc_span::{BytePos, Span};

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

/// The place of the last `text` in `source`.
pub fn place(cx: ReaderCx<'_>, source: &str, text: &str) -> Span {
    let at = source.rfind(text).expect("the source holds the text");
    let start = cx.tcx.hir_root_module().spans.inner_span.lo();
    let offset = |bytes: usize| start + BytePos(u32::try_from(bytes).expect("a short source"));
    let span = Span::with_root_ctxt(offset(at), offset(at + text.len()));
    assert_eq!(cx.source_text(span).as_deref(), Some(text));
    span
}
