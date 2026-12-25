#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`. The crate that
// holds them all is `rustc_driver`, which a test of this crate needs to link.
extern crate rustc_driver as _;
extern crate rustc_infer;
extern crate rustc_middle;
extern crate rustc_span;
extern crate rustc_trait_selection;

mod adapter;
mod core_provider;
mod hand_wiring;
mod known;
mod other_arguments;
mod provided_components;
mod reportable;

pub use adapter::{AskWithProvider, ReadAdaptingImpls};
pub use core_provider::RecognizeByDefinition;
pub use hand_wiring::{
    CompareKeyDefinitions, ReadIsProviderFor, ReadUnexpandedImpl, SearchProviderForImpls,
};
pub use known::{ReadKnownObligation, known_obligation};
pub use other_arguments::MatchOneArgument;
pub use provided_components::SearchEveryTrait;
pub use reportable::{
    NameTraitOfObligation, ReadDelegateBound, RecognizeDeadEndByOwnImpl, RecognizeTableInParent,
    is_blanket_dead_end, is_dispatch_lookup,
};
