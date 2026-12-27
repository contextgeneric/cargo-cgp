//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_facts::{
    BodyCallListerComponent, CallTypeProviderComponent, DefinitionLocatorComponent,
    ImplHeaderReaderComponent, ItemNamerComponent, TypeParamNamerComponent,
};
use cargo_cgp_rustc_bodies::ReadCallsFromHir;
use cargo_cgp_rustc_handle::{NameItemByDefId, NameParamByKind, ReadDefSpan, RustcFactTypes};
use cargo_cgp_rustc_impls::ReadImplTraitRef;
pub use cargo_cgp_rustc_testing::trait_named;
use cargo_cgp_rustc_testing::with_tcx;
use cargo_cgp_rustc_undeclared_traits::{
    FindAmongImplGenerics, PrintTraitRefTrimmed, ReadReceiverBinding, ReadTraitsInScope,
    RecognizeBlanketByImpls, SearchTraitFunctions, SearchTypeArguments, UnifyCallWithSignature,
};
use cargo_cgp_undeclared_traits::{
    BlanketTraitRecognizerComponent, CallScopeReaderComponent, FixedArgumentReaderComponent,
    HeldTypeRecognizerComponent, ImplParamFinderComponent, ReceiverTypeReaderComponent,
    TraitBoundPrinterComponent, TraitFunctionListerComponent,
};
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
        DefinitionLocatorComponent: ReadDefSpan,
        CallScopeReaderComponent: ReadTraitsInScope,
        FixedArgumentReaderComponent: UnifyCallWithSignature,
        ImplHeaderReaderComponent: ReadImplTraitRef,
        HeldTypeRecognizerComponent: SearchTypeArguments,
        ImplParamFinderComponent: FindAmongImplGenerics,
        ItemNamerComponent: NameItemByDefId,
        ReceiverTypeReaderComponent: ReadReceiverBinding,
        TraitBoundPrinterComponent: PrintTraitRefTrimmed,
        TraitFunctionListerComponent: SearchTraitFunctions,
        TypeParamNamerComponent: NameParamByKind,
        BlanketTraitRecognizerComponent: RecognizeBlanketByImpls,
    }
}

/// Compile `items` and run `check` with the compiler's context and the whole source.
pub fn with_items(items: &str, check: impl for<'tcx> FnOnce(ReaderCx<'tcx>, &str) + Send) {
    let source = format!("use cgp::prelude::*;\n{items}\n");
    with_tcx(&source, |tcx| check(ReaderCx { tcx }, &source));
}
