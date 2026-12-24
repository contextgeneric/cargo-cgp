//! The fix facts a leaf's `help` names, read once the leaf is classified.
//!
//! [`required_type`] reads the type a requirement gives a missing field, [`near_miss`] finds a
//! similar field or variant the program wrote, [`other_arguments`] names the argument a provider
//! does not implement its provider trait for, [`hand_wiring`] recognizes a component wired by a
//! hand-written `DelegateComponent` impl without its `IsProviderFor`, and the hints for a type
//! wired where a provider belongs: [`adapter`] names the adapter that makes it one,
//! [`provided_components`](mod@provided_components) the other components it provides, and
//! [`core_provider`] the `cgp` construct that serves where a misused core provider cannot.
//! [`dyn_field`] names what a `UseDyn` component's field must hold, and [`dispatch_mismatch`] what
//! gives a dispatched variant's associated type. Two modules answer the compiler's part of what
//! `cargo-cgp-wiring` decides: `routing` for the statement that a context's wiring lacks when no
//! lookup reaches the entries it wires for a component, and `key_segment` for the generic key that
//! a near miss without a parameter's segment should be written as.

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
