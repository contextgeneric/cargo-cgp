//! A provider impl for `UseDispatch` beside the one that `#[derive_dispatch]` writes.
//!
//! The macro's impl covers every extensible type, and `String` may become one, so the two overlap.
//! The macro's impl has a dispatch walk among its bounds, as that of `#[cgp_auto_dispatch]` has. It
//! shares its place with the other impls that `#[cgp_component]` writes, so the tool finds more
//! than two impls at the carets. It keeps rustc's `E0119` on `Encoder`, which names neither the
//! macro nor a fix, and drops the one on `IsProviderFor`.
//!
//! CGP error class: impl beside a dispatch macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/dispatch-overlap.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(Encoder)]
#[derive_dispatch]
pub trait CanEncode<T> {
    fn encode(&self, #[dispatch] value: &T) -> String;
}

#[cgp_impl(UseDispatch)]
impl Encoder<String> {
    fn encode(&self, value: &String) -> String {
        value.clone()
    }
}

fn main() {}
