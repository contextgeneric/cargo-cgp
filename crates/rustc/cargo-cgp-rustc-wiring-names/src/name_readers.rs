//! The readers of this crate as one provider.

use cargo_cgp_wiring_names::{
    AttributeReaderComponent, ComponentListerComponent, EditablePlaceRecognizerComponent,
    HidingCrateFinderComponent, ImportPathCounterComponent, KeyedConsumerFinderComponent,
    MarkedKeyReaderComponent, NameSlotListerComponent, NamedDefinitionFinderComponent,
    OtherEntryFinderComponent, ParamNameListerComponent, ProviderHeaderFinderComponent,
    ProviderNameListerComponent, RequirementPrinterComponent, ScopeReaderComponent,
    ShortNameListerComponent, StatementKeyListerComponent, StatementKeyRecognizerComponent,
    UsePlaceFinderComponent, WrittenKeyReaderComponent,
};
use cgp::prelude::*;

use crate::{
    CompareEntries, CompareSourceFiles, CompareWithStatementBound, CountPathsInModules,
    FindConsumerOfMarker, FindFirstUse, ListImplementors, PrintAsCompiler, ReadHeaderFromHir,
    ReadKeyFromSource, ReadMarkerImplBeside, ReadOwnGenerics, ReadSlotsFromHir,
    ReadStatementBounds, ReadTextBeforeImpl, ReadUseItems, SearchDefiningCrate, SearchDefinitions,
    SearchKeyModules, SearchProviderTraits,
};

/// Answers the questions that `cargo-cgp-wiring-names` defines, each with a reader of this crate. A
/// context that joins `DefaultNamespace` wires it at the path `@cargo_cgp.wiring_names`.
pub struct WiringNameReaders;

delegate_components! {
    WiringNameReaders {
        NameSlotListerComponent: ReadSlotsFromHir,
        StatementKeyListerComponent: ReadStatementBounds,
        StatementKeyRecognizerComponent: CompareWithStatementBound,
        ShortNameListerComponent: SearchKeyModules,
        WrittenKeyReaderComponent: ReadKeyFromSource,
        OtherEntryFinderComponent: CompareEntries,
        ProviderHeaderFinderComponent: ReadHeaderFromHir,
        MarkedKeyReaderComponent: ReadMarkerImplBeside,
        ComponentListerComponent: SearchProviderTraits,
        KeyedConsumerFinderComponent: FindConsumerOfMarker,
        NamedDefinitionFinderComponent: SearchDefinitions,
        ProviderNameListerComponent: ListImplementors,
        RequirementPrinterComponent: PrintAsCompiler,
        ParamNameListerComponent: ReadOwnGenerics,
        ScopeReaderComponent: ReadUseItems,
        HidingCrateFinderComponent: SearchDefiningCrate,
        ImportPathCounterComponent: CountPathsInModules,
        UsePlaceFinderComponent: FindFirstUse,
        EditablePlaceRecognizerComponent: CompareSourceFiles,
        AttributeReaderComponent: ReadTextBeforeImpl,
    }
}
