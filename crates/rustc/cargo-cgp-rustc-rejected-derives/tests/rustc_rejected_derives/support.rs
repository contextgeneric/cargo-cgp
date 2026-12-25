//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_facts::{
    DefIdTypeProviderComponent, ItemNamerComponent, SourceTextReaderComponent,
    SpanTypeProviderComponent,
};
use cargo_cgp_rejected_derives::LocalEnumListerComponent;
use cargo_cgp_rustc_handle::{NameItemByDefId, ReadSourceMap};
use cargo_cgp_rustc_rejected_derives::ScanLocalEnums;
use cargo_cgp_rustc_testing::with_tcx;
use cgp::prelude::*;
use rustc_middle::ty::TyCtxt;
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
        DefIdTypeProviderComponent: UseType<DefId>,
        SpanTypeProviderComponent: UseType<Span>,
        ItemNamerComponent: NameItemByDefId,
        LocalEnumListerComponent: ScanLocalEnums,
        SourceTextReaderComponent: ReadSourceMap,
    }
}

/// Compile `items` and run `check` with the compiler's context and the whole source.
pub fn with_items(items: &str, check: impl for<'tcx> FnOnce(ReaderCx<'tcx>, &str) + Send) {
    let source = format!("use cgp::prelude::*;\n{items}\n");
    with_tcx(&source, |tcx| check(ReaderCx { tcx }, &source));
}
