//! A call with a `Box<dyn DynDispatchEncoder<App> + Send>`, where the table of `App` has an entry
//! for the `Box` without `Send`.
//!
//! Each set of auto traits makes another type, so the entry for
//! `Box<dyn DynDispatchEncoder<App>>` does not serve the value. The tool reports that
//! `RedirectLookup<App, @EncoderComponent>` does not implement `Encoder` for the type with `Send`,
//! and lists unrelated impls. Nothing says that the entry for this type is missing.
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
    let value: Box<dyn DynDispatchEncoder<App> + Send> = Box::new("text".to_owned());
    let _bytes = App.encode(&value);
}
