//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_facts::{
    ByteRangeReaderComponent, DefIdTypeProviderComponent, ImplHeaderReaderComponent,
    ItemNamerComponent, ObligationTypeProviderComponent, SpanTypeProviderComponent,
    TyTypeProviderComponent,
};
use cargo_cgp_rustc_handle::{NameItemByDefId, ReadRangeOfSpan};
use cargo_cgp_rustc_impls::ReadImplTraitRef;
pub use cargo_cgp_rustc_testing::trait_named;
use cargo_cgp_rustc_testing::with_tcx;
use cargo_cgp_rustc_undeclared_requirements::{
    PrintBoundOnSelf, ReadAssociatedItems, ReadBlanketImpls, ReadImplsWithContextParam,
    ReadMethodsAround, ReadSourceBefore, ReadTraitClauses, SearchTraits,
};
use cargo_cgp_undeclared_requirements::{
    AssociatedItemListerComponent, BlanketImplListerComponent, ContextBoundPrinterComponent,
    ContextParamImplListerComponent, MethodOwnerListerComponent, PrecedingTextReaderComponent,
    TraitRequirementListerComponent, TraitSearcherComponent,
};
use cgp::prelude::*;
use rustc_middle::ty::{self, Ty, TyCtxt};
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
        ObligationTypeProviderComponent: UseType<ty::PolyTraitClause<'tcx>>,
        AssociatedItemListerComponent: ReadAssociatedItems,
        BlanketImplListerComponent: ReadBlanketImpls,
        ByteRangeReaderComponent: ReadRangeOfSpan,
        ContextBoundPrinterComponent: PrintBoundOnSelf,
        ContextParamImplListerComponent: ReadImplsWithContextParam,
        ImplHeaderReaderComponent: ReadImplTraitRef,
        ItemNamerComponent: NameItemByDefId,
        MethodOwnerListerComponent: ReadMethodsAround,
        PrecedingTextReaderComponent: ReadSourceBefore,
        TraitRequirementListerComponent: ReadTraitClauses,
        TraitSearcherComponent: SearchTraits,
    }
}

/// Compile `items` and run `check` with the compiler's context and the whole source.
pub fn with_items(items: &str, check: impl for<'tcx> FnOnce(ReaderCx<'tcx>, &str) + Send) {
    let source = format!("use cgp::prelude::*;\n{items}\n");
    with_tcx(&source, |tcx| check(ReaderCx { tcx }, &source));
}
