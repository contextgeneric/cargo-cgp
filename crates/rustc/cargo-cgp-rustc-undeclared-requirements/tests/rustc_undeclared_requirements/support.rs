//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_facts::{ByteRangeReaderComponent, ImplHeaderReaderComponent, ItemNamerComponent};
use cargo_cgp_rustc_handle::{NameItemByDefId, ReadRangeOfSpan, RustcFactTypes};
use cargo_cgp_rustc_impls::ReadImplTraitRef;
pub use cargo_cgp_rustc_testing::trait_named;
use cargo_cgp_rustc_testing::{with_expanded_tcx, with_tcx};
use cargo_cgp_rustc_undeclared_requirements::{
    CheckTraitAndLifetimes, PrintBoundOnSelf, PrintBoundsAsErrors, ReadAssociatedTypes,
    ReadBlanketImpls, ReadImplsWithContextParam, ReadItemsAround, ReadResolvedPaths,
    ReadSourceBefore, ReadTraitClauses, ReadUnresolvedTypes, SearchTraits, WalkBoundArguments,
};
use cargo_cgp_undeclared_requirements::{
    AssociatedTypeListerComponent, BareTypeListerComponent, BlanketImplListerComponent,
    BoundDeclarationCheckerComponent, ContextBoundPrinterComponent,
    ContextParamImplListerComponent, ErrorBoundPrinterComponent, ItemsAroundListerComponent,
    NamedItemListerComponent, PathTraitReaderComponent, PrecedingTextReaderComponent,
    TraitRequirementListerComponent, TraitSearcherComponent,
};
use cgp::prelude::*;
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
        AssociatedTypeListerComponent: ReadAssociatedTypes,
        BareTypeListerComponent: ReadUnresolvedTypes,
        BlanketImplListerComponent: ReadBlanketImpls,
        ByteRangeReaderComponent: ReadRangeOfSpan,
        ContextBoundPrinterComponent: PrintBoundOnSelf,
        BoundDeclarationCheckerComponent: CheckTraitAndLifetimes,
        NamedItemListerComponent: WalkBoundArguments,
        ErrorBoundPrinterComponent: PrintBoundsAsErrors,
        ContextParamImplListerComponent: ReadImplsWithContextParam,
        ImplHeaderReaderComponent: ReadImplTraitRef,
        ItemNamerComponent: NameItemByDefId,
        ItemsAroundListerComponent: ReadItemsAround,
        PathTraitReaderComponent: ReadResolvedPaths,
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

/// Run `check` as [`with_items`] does, over `items` that hold a name that does not resolve.
pub fn with_unresolved_items(
    items: &str,
    check: impl for<'tcx> FnOnce(ReaderCx<'tcx>, &str) + Send,
) {
    let source = format!("use cgp::prelude::*;\n{items}\n");
    with_expanded_tcx(&source, |tcx| check(ReaderCx { tcx }, &source));
}
