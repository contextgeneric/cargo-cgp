//! The readers of this crate as one provider.

use cargo_cgp_entry_generics::{
    EntryTraitReaderComponent, ImplParamListerComponent, NamedParamListerComponent,
    OwnNameNamespaceDescriberComponent, ParamBoundListerComponent, ParamImplListerComponent,
    ParamReplacerComponent, StatementTypeReaderComponent,
};
use cgp::prelude::*;

use crate::{
    DescribeLookupTraitTrimmed, InstantiateParam, ListImplsDeclaringParam, ReadImplGenerics,
    ReadParamBounds, ReadUseTypeOfStatement, RecognizeEntryTraits, WalkForParams,
};

/// Answers the questions that `cargo-cgp-entry-generics` defines, each with a reader of this crate.
/// A context that joins `DefaultNamespace` wires it at the path `@cargo_cgp.entry_generics`.
pub struct EntryGenericReaders;

delegate_components! {
    EntryGenericReaders {
        ParamImplListerComponent: ListImplsDeclaringParam,
        ParamBoundListerComponent: ReadParamBounds,
        ImplParamListerComponent: ReadImplGenerics,
        NamedParamListerComponent: WalkForParams,
        ParamReplacerComponent: InstantiateParam,
        EntryTraitReaderComponent: RecognizeEntryTraits,
        StatementTypeReaderComponent: ReadUseTypeOfStatement,
        OwnNameNamespaceDescriberComponent: DescribeLookupTraitTrimmed,
    }
}
