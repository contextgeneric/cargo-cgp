//! The class detectors: recognizing a CGP mistake the compiler reports in its own terms, and
//! filling the rustc-free model the emitter words.
//!
//! The detectors import the resolver's [`query`](crate::resolve::query) layer and
//! [`cgp_item`](crate::resolve::query) recognizers, and one another, never the rest of the
//! resolver. See `cgp-knowledge-base/cargo-cgp/implementation/reshapes/README.md`.

mod ambiguous_names;
mod auto_dispatch_overlap;
mod body_mistake;
mod check_tables;
mod conflict;
mod definition;
mod definition_facts;
mod enclosing_definition;
mod entry_generics;
mod getter_copy;
mod misspelling_decision;
mod orphan;
mod rejected_derive;
mod requirement_decision;
mod trait_misuse;
mod undeclared;
mod unimported_decision;
mod wiring_name;

pub use ambiguous_names::ambiguous_type_names;
pub use auto_dispatch_overlap::classify_auto_dispatch_overlap;
pub use body_mistake::{
    detect_log_field_not_log_value, detect_question_mark_on_foreign_error, detect_untyped_raise,
    detect_wrap_foreign_error,
};
pub use check_tables::{
    CountConsumerGenerics, FindCheckImplBySelfTy, MatchProviderImpls, PrintTyUnerased,
    ReadCheckMacroOfExpansion, ReadCheckSupertrait, RecognizeCheckMacroDefinition, check_macro_at,
};
pub use conflict::{CompareKeysByUnifying, DescribeLookupTrait, RecognizeIsProviderFor};
pub use definition::*;
pub use definition_facts::*;
pub use enclosing_definition::*;
pub use entry_generics::{
    DescribeLookupTraitTrimmed, EraseRegions, InstantiateParam, ListImplsDeclaringParam,
    ReadImplGenerics, ReadParamBounds, RecognizeEntryTraits, RecognizeRedirectLookup,
    WalkForParams,
};
pub use getter_copy::detect_getter_returns_non_copy;
pub use misspelling_decision::*;
pub use orphan::{ListOrphanImpls, ReadTriggerOfTableParam, RecognizeByMacroDefinition};
pub use rejected_derive::rejected_derive_enums;
pub use requirement_decision::*;
pub use trait_misuse::*;
pub use undeclared::*;
pub use unimported_decision::*;
pub use wiring_name::*;
