//! Recognizing a wiring key, a wiring value, a `#[cgp_impl]` provider, or the component a provider
//! header derives, that does not resolve.
//!
//! A consumer trait written as a key fails while the compiler lowers the generated impl's header
//! (`E0782`), so it is recognized as it is emitted
//! ([`ClassifyConsumerTraitAsKey`]). A name that resolves to nothing fails during name resolution
//! (`E0425`), before the HIR exists, so those are recognized together once resolution is over
//! ([`PlanUnresolvedNames`]), from the driver's `after_expansion` callback.

mod attribute_naming;
mod consequence;
mod header_decision;
mod name_facts;
mod name_fix;
mod name_slot;
mod plan;
mod provider_header;
mod readers;
mod scope;
mod slot;
mod use_place;

pub use attribute_naming::*;
pub use consequence::*;
pub use header_decision::*;
pub use name_facts::*;
pub use name_fix::*;
pub use name_slot::*;
pub use plan::*;
pub use readers::*;
