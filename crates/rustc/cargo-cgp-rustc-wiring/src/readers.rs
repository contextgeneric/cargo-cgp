//! The readers of this crate as one provider.

use cargo_cgp_wiring::{
    NamespaceLookupReaderComponent, PathRendererComponent, RegisteredPathFinderComponent,
    SegmentComparerComponent,
};
use cgp::prelude::*;

use crate::{CompareWithoutLifetimes, ReadLookupOfBound, SearchRegistrations, SpellPathCons};

/// Answers the questions that `cargo-cgp-wiring` defines, each with a reader of this crate. A
/// context that joins `DefaultNamespace` wires it at the path `@cargo_cgp.wiring`.
pub struct WiringReaders;

delegate_components! {
    WiringReaders {
        PathRendererComponent: SpellPathCons,
        SegmentComparerComponent: CompareWithoutLifetimes,
        RegisteredPathFinderComponent: SearchRegistrations,
        NamespaceLookupReaderComponent: ReadLookupOfBound,
    }
}
