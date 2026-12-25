//! What the decisions on the classes of mistakes ask of the compiler: the providers of the facts
//! that the rustc-free crate of each class states, and the few readers that the emitter calls
//! itself.
//!
//! These modules import the resolver's [`query`](crate::resolve::query) layer and
//! [`cgp_item`](crate::resolve::query) recognizers, and one another, never the rest of the
//! resolver. See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/README.md`.

mod ambiguous_names;
mod auto_dispatch_overlap;
mod body_mistake;
mod check_tables;
mod composite_step;
mod conflict;
mod definition;
mod entry_generics;
mod getter_copy;
mod orphan;
mod rejected_derive;
mod trait_misuse;
mod undeclared;
mod wiring_name;

pub use ambiguous_names::ambiguous_type_names;
pub use auto_dispatch_overlap::ReadWalkClauses;
pub use body_mistake::*;
pub use check_tables::{
    CountConsumerGenerics, FindCheckImplBySelfTy, MatchProviderImpls, ReadCheckMacroOfExpansion,
    ReadCheckSupertrait, RecognizeCheckMacroDefinition, check_macro_at,
};
pub use composite_step::*;
pub use conflict::{CompareKeysByUnifying, DescribeLookupTrait, RecognizeIsProviderFor};
pub use definition::*;
pub use entry_generics::{
    DescribeLookupTraitTrimmed, EraseRegions, InstantiateParam, ListImplsDeclaringParam,
    ReadImplGenerics, ReadParamBounds, RecognizeEntryTraits, RecognizeRedirectLookup,
    WalkForParams,
};
pub use getter_copy::{AskSolverForCopy, ReadCopyCallsFromHir};
pub use orphan::{ListOrphanImpls, ReadTriggerOfTableParam, RecognizeByMacroDefinition};
pub use rejected_derive::ScanLocalEnums;
pub use trait_misuse::*;
pub use undeclared::*;
pub use wiring_name::*;
