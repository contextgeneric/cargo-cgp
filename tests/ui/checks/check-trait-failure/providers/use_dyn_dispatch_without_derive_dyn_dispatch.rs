//! `UseDynDispatch` wired for a component that lacks `#[derive_dyn_dispatch]`.
//!
//! `#[derive_dyn_dispatch]` implements the provider trait for `UseDynDispatch`, and `CanEncode`
//! lacks the attribute. The entry for `Box<dyn AnyValue>` therefore names a provider that does
//! not implement `Encoder`. `check_components!` fails, and the tool reports that `UseDynDispatch`
//! is not a provider of `Encoder`.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E115

use cgp::core::component::UseDynDispatch;
use cgp::prelude::*;

#[cgp_component(Encoder)]
pub trait CanEncode<Value> {
    fn encode(&self, value: &Value) -> Vec<u8>;
}

pub trait AnyValue {}

pub struct App;

delegate_components! {
    App {
        open EncoderComponent;

        @EncoderComponent.Box<dyn AnyValue>: UseDynDispatch,
    }
}

check_components! { App { EncoderComponent: Box<dyn AnyValue> } }

fn main() {}
