//! The readers of this crate as one provider.

use cargo_cgp_trait_misuse::{
    ContextImplListerComponent, MissingMarkerRecognizerComponent, TypeImplListerComponent,
    TypeParamCounterComponent,
};
use cgp::prelude::*;

use crate::{CountOwnTypeParams, ReadContextImpls, ReadImplsForType, SearchMarkerImpls};

/// Answers the questions that `cargo-cgp-trait-misuse` defines, each with a reader of this crate. A
/// context that joins `DefaultNamespace` wires it at the path `@cargo_cgp.trait_misuse`.
pub struct TraitMisuseReaders;

delegate_components! {
    TraitMisuseReaders {
        ContextImplListerComponent: ReadContextImpls,
        TypeImplListerComponent: ReadImplsForType,
        TypeParamCounterComponent: CountOwnTypeParams,
        MissingMarkerRecognizerComponent: SearchMarkerImpls,
    }
}
