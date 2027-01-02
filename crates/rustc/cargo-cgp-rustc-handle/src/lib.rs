#![doc = include_str!("../README.md")]
#![feature(rustc_private)]
// Every public item carries a doc line, which the crate's clippy and doc runs hold.
#![warn(missing_docs)]

// The compiler's internal libraries come from the sysroot through `rustc_private`. The crate that
// holds them all is `rustc_driver`, which a test of this crate needs to link.
extern crate rustc_driver as _;
extern crate rustc_middle;
extern crate rustc_span;

mod bound;
mod byte_range;
mod cgp_crates;
mod definition_span;
mod fact_types;
mod item_name;
mod name_anchor;
mod omitted_lifetime;
mod orphan_rule;
mod outside_binder;
mod param;
mod source_text;
mod tcx;
mod trait_params;
mod trait_path;

pub use bound::{BindBound, ReadBoundParts, ReadContextArgument};
pub use byte_range::{ReadRangeOfSpan, byte_range, same_range};
pub use cgp_crates::{crate_uses_cgp, is_cgp_crate_trait, links_cgp};
pub use definition_span::ReadDefSpan;
pub use fact_types::RustcFactTypes;
pub use item_name::{
    NameItemByDefId, NameTraitByPath, NameTypeByDefinition, trait_name, type_name,
};
pub use name_anchor::{find_cgp_trait, is_cgp_item};
pub use omitted_lifetime::FindLifetimeInParts;
pub use orphan_rule::is_local_to_orphan_rule;
pub use outside_binder::trait_ref_outside_binder;
pub use param::{NameParamByKind, RecognizeParamByKind};
pub use source_text::ReadSourceMap;
pub use tcx::HasTcx;
pub use trait_params::ReadTraitGenerics;
pub use trait_path::trait_path_named;
