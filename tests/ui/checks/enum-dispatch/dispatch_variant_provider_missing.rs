//! An enum wired to `UseDispatch` while one of its variants' payloads has no provider.
//!
//! `@EncoderComponent.FooBar: UseDispatch` sends each variant's payload back through the context's
//! own wiring, and the context wires `Foo` but not `Bar`. The walk's step for `Bar` reaches the
//! missing entry: ``[CGP-E001] missing wiring for `@EncoderComponent.Bar` on `App` ``.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E105 CGP-E113

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(Encoder)]
#[derive_dispatch]
pub trait CanEncode<T> {
    fn encode(&self, #[dispatch] value: &T) -> String;
}

#[derive(CgpData)]
pub enum FooBar {
    Foo(Foo),
    Bar(Bar),
}

pub struct Foo(pub u32);
pub struct Bar(pub String);

#[cgp_impl(new EncodeFoo)]
impl Encoder<Foo> {
    fn encode(&self, value: &Foo) -> String {
        format!("foo:{}", value.0)
    }
}

pub struct App;

delegate_components! {
    App {
        open EncoderComponent;

        @EncoderComponent.Foo: EncodeFoo,
        @EncoderComponent.FooBar: UseDispatch,
    }
}

check_components! {
    App {
        EncoderComponent: FooBar,
    }
}

fn main() {}
