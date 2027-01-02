//! A value converted to a trait object of `DynDispatchEncoder<App>`, where `App` has no entry for
//! the type of the value.
//!
//! `u64` implements `DynDispatchEncoder<App>` only when `App: CanEncode<u64>`, and the table of
//! `App` has no `@EncoderComponent.u64`. The conversion in `main` therefore fails. The tool
//! reports that `RedirectLookup<App, @EncoderComponent>` does not implement `Encoder<u64>`, and
//! lists unrelated impls. Nothing says that the entry is missing. A check of
//! `EncoderComponent: u64` does say so.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E002

use cgp::core::component::UseDynDispatch;
use cgp::prelude::*;

#[cgp_component(Encoder)]
#[derive_dyn_dispatch]
pub trait CanEncode<Value> {
    fn encode(&self, #[dispatch] value: &Value) -> Vec<u8>;
}

#[cgp_impl(new EncodeString)]
impl Encoder<String> {
    fn encode(&self, value: &String) -> Vec<u8> {
        value.as_bytes().to_vec()
    }
}

pub struct App;

delegate_components! {
    App {
        open EncoderComponent;

        @EncoderComponent.String: EncodeString,
        @EncoderComponent.Box<dyn DynDispatchEncoder<App>>: UseDynDispatch,
    }
}

fn main() {
    let _value: Box<dyn DynDispatchEncoder<App>> = Box::new(1u64);
}
