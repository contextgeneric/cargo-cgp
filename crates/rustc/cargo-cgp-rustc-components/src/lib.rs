#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`. The crate that
// holds them all is `rustc_driver`, which a test of this crate needs to link.
extern crate rustc_driver as _;
extern crate rustc_hir;
extern crate rustc_middle;
extern crate rustc_span;

mod component;
mod key_modules;

pub use component::{
    FindBoundTypeByKey, ReadAbstractTypeImpls, ReadConsumerBlanket, ReadProviderBlanket,
    ReadProviderGenerics, SearchConsumerBlankets, SearchProviderBlankets,
    abstract_type_component_marker, bound_type, component_params, consumer_of_provider,
    consumer_provider_trait, is_component_marker, is_consumer_trait, is_provider_trait,
    marker_provider_trait, marker_to_consumer, provider_blanket_marker,
};
pub use key_modules::{KeyModules, has_type_marker, key_modules, key_modules_by_name, reexport};
