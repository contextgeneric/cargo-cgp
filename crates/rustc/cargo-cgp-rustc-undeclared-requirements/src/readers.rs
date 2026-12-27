//! The readers of this crate as one provider.

use cargo_cgp_undeclared_requirements::{
    AssociatedTypeListerComponent, BareTypeListerComponent, BlanketImplListerComponent,
    BoundDeclarationCheckerComponent, ContextBoundPrinterComponent,
    ContextParamImplListerComponent, ErrorBoundPrinterComponent, ItemsAroundListerComponent,
    NamedItemListerComponent, PathTraitReaderComponent, PrecedingTextReaderComponent,
    TraitRequirementListerComponent, TraitSearcherComponent,
};
use cgp::prelude::*;

use crate::{
    CheckTraitAndLifetimes, PrintBoundOnSelf, PrintBoundsAsErrors, ReadAssociatedTypes,
    ReadBlanketImpls, ReadImplsWithContextParam, ReadItemsAround, ReadResolvedPaths,
    ReadSourceBefore, ReadTraitClauses, ReadUnresolvedTypes, SearchTraits, WalkBoundArguments,
};

/// Answers the questions that `cargo-cgp-undeclared-requirements` defines, each with a reader of
/// this crate. A context that joins `DefaultNamespace` wires it at the path
/// `@cargo_cgp.undeclared_requirements`.
pub struct UndeclaredRequirementReaders;

delegate_components! {
    UndeclaredRequirementReaders {
        ContextParamImplListerComponent: ReadImplsWithContextParam,
        TraitRequirementListerComponent: ReadTraitClauses,
        ContextBoundPrinterComponent: PrintBoundOnSelf,
        BoundDeclarationCheckerComponent: CheckTraitAndLifetimes,
        NamedItemListerComponent: WalkBoundArguments,
        ErrorBoundPrinterComponent: PrintBoundsAsErrors,
        ItemsAroundListerComponent: ReadItemsAround,
        BlanketImplListerComponent: ReadBlanketImpls,
        AssociatedTypeListerComponent: ReadAssociatedTypes,
        BareTypeListerComponent: ReadUnresolvedTypes,
        TraitSearcherComponent: SearchTraits,
        PathTraitReaderComponent: ReadResolvedPaths,
        PrecedingTextReaderComponent: ReadSourceBefore,
    }
}
