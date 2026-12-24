//! The fix facts a leaf's `help` names, read once the leaf is classified.
//!
//! [`near_miss`] finds a similar field or variant the program wrote. The other modules answer the
//! compiler's part of what a domain's crate decides.
//!
//! For `cargo-cgp-fields`, [`required_type`] reads the type a requirement gives a missing field.
//!
//! For `cargo-cgp-providers`, [`other_arguments`] matches a provider's impls one argument at a
//! time, and [`hand_wiring`] reads the impls beside a hand-written `DelegateComponent` impl. Three
//! modules serve the hints for a type wired where a provider belongs: [`adapter`] for the adapters
//! that make it one, [`provided_components`] for the other components it provides, and
//! [`core_provider`] for a misused core provider.
//!
//! For `cargo-cgp-wiring`, `routing` serves the statement that a context's wiring lacks when no
//! lookup reaches the entries it wires for a component, and `key_segment` the generic key that a
//! near miss without a parameter's segment should be written as.
//!
//! For `cargo-cgp-bounds`, `dyn_field` recognizes a `UseDyn` component and the trait that
//! `#[derive_dyn]` generates for it, and `dispatch_mismatch` finds what gives a dispatched
//! variant's associated type.

mod adapter;
mod core_provider;
mod dispatch_mismatch;
mod dyn_field;
mod hand_wiring;
mod key_segment;
mod near_miss;
mod other_arguments;
mod provided_components;
mod required_type;
mod routing;

pub use adapter::*;
pub use core_provider::*;
pub use dispatch_mismatch::*;
pub use dyn_field::*;
pub use hand_wiring::*;
pub use key_segment::*;
pub use near_miss::*;
pub use other_arguments::*;
pub use provided_components::*;
pub use required_type::*;
pub use routing::*;
