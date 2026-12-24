//! Reading from the compiler what the decisions on a wiring key, a wiring value, a `#[cgp_impl]`
//! provider, or the component a provider header derives ask, when it does not resolve.
//!
//! A consumer trait written as a key fails while the compiler lowers the generated impl's header
//! (`E0782`), so a stage recognizes it as it is emitted. A name that resolves to nothing fails
//! during name resolution (`E0425`), before the HIR exists, so those are recognized together once
//! resolution is over, from the driver's `after_expansion` callback.

mod provider_header;
mod readers;
mod scope;
mod slot;
mod use_place;

pub use readers::*;
