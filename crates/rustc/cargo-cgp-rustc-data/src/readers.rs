//! The readers of this crate as one provider.

use cargo_cgp_data::{
    DataBoundReaderComponent, FieldStepListerComponent, OnlyMethodNamerComponent,
    OptionalConversionFinderComponent, PartialCounterpartFinderComponent,
    RequiredStateReaderComponent, SimilarVariantFinderComponent,
};
use cgp::prelude::*;

use crate::{
    CompareVariantNames, FindToOptional, LookUpCounterpart, ReadDataTraitBound, ReadRequiredMapper,
    SearchBuilderSteps, SearchTraitItems,
};

/// Answers the questions that `cargo-cgp-data` defines, each with a reader of this crate. A context
/// that joins `DefaultNamespace` wires it at the path `@cargo_cgp.data`.
pub struct DataReaders;

delegate_components! {
    DataReaders {
        DataBoundReaderComponent: ReadDataTraitBound,
        RequiredStateReaderComponent: ReadRequiredMapper,
        FieldStepListerComponent: SearchBuilderSteps,
        SimilarVariantFinderComponent: CompareVariantNames,
        OnlyMethodNamerComponent: SearchTraitItems,
        OptionalConversionFinderComponent: FindToOptional,
        PartialCounterpartFinderComponent: LookUpCounterpart,
    }
}
