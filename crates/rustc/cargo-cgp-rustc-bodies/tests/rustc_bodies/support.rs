//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_facts::{
    BodyCallListerComponent, CallTypeProviderComponent, ImplHeaderReaderComponent,
    ItemNamerComponent, SourceTextReaderComponent,
};
use cargo_cgp_rustc_bodies::ReadCallsFromHir;
use cargo_cgp_rustc_handle::{NameItemByDefId, ReadSourceMap, RustcFactTypes};
use cargo_cgp_rustc_impls::ReadImplTraitRef;
use cargo_cgp_rustc_testing::with_tcx;
use cgp::prelude::*;
use rustc_hir::HirId;
use rustc_middle::ty::TyCtxt;

/// The compiler handle, as the context that the readers take it from.
#[derive(Clone, Copy, HasField)]
pub struct ReaderCx<'tcx> {
    /// The compiler handle.
    pub tcx: TyCtxt<'tcx>,
}

delegate_components! {
    <'tcx> ReaderCx<'tcx> {
        namespace DefaultNamespace;

        @cargo_cgp.facts.types: RustcFactTypes<'tcx>,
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
