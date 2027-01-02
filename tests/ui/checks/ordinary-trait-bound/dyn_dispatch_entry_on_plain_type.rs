//! `UseDynDispatch` wired for a type that is not a pointer.
//!
//! `UseDynDispatch` reads the value behind a pointer, so it is a provider of `Encoder` only for a
//! type with `Deref`. The entry `@EncoderComponent.u64: UseDynDispatch` compiles, and
//! `check_components!` on `EncoderComponent: u64` fails. The tool ends at the bound `u64: Deref`.
//!
//! The entry of a trait object names its pointer, as `Box<dyn DynDispatchEncoder<App>>`.
//!
//! CGP error class: unsatisfied ordinary trait bound (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/ordinary-trait-bound.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E117

use cgp::core::component::UseDynDispatch;
use cgp::prelude::*;

#[cgp_component(Encoder)]
#[derive_dyn_dispatch]
pub trait CanEncode<Value> {
    fn encode(&self, #[dispatch] value: &Value) -> Vec<u8>;
}

pub struct App;

delegate_components! {
    App {
        open EncoderComponent;

        @EncoderComponent.u64: UseDynDispatch,
    }
}

check_components! { App { EncoderComponent: u64 } }

fn main() {}
