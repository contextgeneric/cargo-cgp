//! The compiler's context for the tests, with the readers that they ask.

use cargo_cgp_facts::{
    DefIdTypeProviderComponent, ItemNamerComponent, SourceTextReaderComponent,
    SpanTypeProviderComponent,
};
use cargo_cgp_rustc_handle::{NameItemByDefId, ReadSourceMap};
pub use cargo_cgp_rustc_testing::trait_named;
use cargo_cgp_rustc_testing::with_expanded_tcx;
use cargo_cgp_rustc_wiring_names::{
    CompareEntries, CompareSourceFiles, FindConsumerOfMarker, FindFirstUse, ListImplementors,
    PrintAsCompiler, ReadHeaderFromHir, ReadKeyFromSource, ReadMarkerImplBeside, ReadOwnGenerics,
    ReadSlotsFromHir, ReadTextBeforeImpl, ReadUseItems, SearchDefinitions, SearchProviderTraits,
};
use cargo_cgp_wiring_names::{
    AttributeReaderComponent, ComponentListerComponent, EditablePlaceRecognizerComponent,
    KeyedConsumerFinderComponent, MarkedKeyReaderComponent, NameSlotListerComponent,
    NamedDefinitionFinderComponent, OtherEntryFinderComponent, ParamNameListerComponent,
    ProviderHeaderFinderComponent, ProviderNameListerComponent, RequirementPrinterComponent,
    ScopeReaderComponent, UsePlaceFinderComponent, WrittenKeyReaderComponent,
};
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
        AttributeReaderComponent: ReadTextBeforeImpl,
        ComponentListerComponent: SearchProviderTraits,
        EditablePlaceRecognizerComponent: CompareSourceFiles,
        ItemNamerComponent: NameItemByDefId,
        KeyedConsumerFinderComponent: FindConsumerOfMarker,
        MarkedKeyReaderComponent: ReadMarkerImplBeside,
        NameSlotListerComponent: ReadSlotsFromHir,
        NamedDefinitionFinderComponent: SearchDefinitions,
        OtherEntryFinderComponent: CompareEntries,
        ParamNameListerComponent: ReadOwnGenerics,
        ProviderHeaderFinderComponent: ReadHeaderFromHir,
        ProviderNameListerComponent: ListImplementors,
        RequirementPrinterComponent: PrintAsCompiler,
        ScopeReaderComponent: ReadUseItems,
        SourceTextReaderComponent: ReadSourceMap,
        UsePlaceFinderComponent: FindFirstUse,
        WrittenKeyReaderComponent: ReadKeyFromSource,
    }
}

/// A module with a component, a provider of it, and a component with parameters.
const SHOP: &str = "pub mod shop {
    use cgp::prelude::*;
    #[cgp_component(Greeter)]
    pub trait CanGreet { fn greet(&self); }
    pub struct GreetHello;
    #[cgp_impl(GreetHello)]
    impl Greeter { fn greet(&self) {} }
    #[cgp_component { name: ReaderComponent<'a, T>, provider: Reader }]
    pub trait CanRead<'a, T> { fn read(&self, from: &'a T); }
}
";

/// Resolve the names of `items`, after [`SHOP`], and run `check` with the compiler's context and
/// the whole source.
pub fn with_names(items: &str, check: impl for<'tcx> FnOnce(ReaderCx<'tcx>, &str) + Send) {
    let source = format!("{SHOP}{items}\n");
    with_expanded_tcx(&source, |tcx| check(ReaderCx { tcx }, &source));
}
