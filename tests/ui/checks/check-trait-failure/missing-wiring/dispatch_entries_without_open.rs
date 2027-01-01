//! Per-type encoder entries and a `UseDispatch` entry without `open EncoderComponent;`.
//!
//! `App` wires `@EncoderComponent.Foo`, `@EncoderComponent.Bar`, and `@EncoderComponent.FooBar`.
//! The component reaches these entries only through the redirect that `open` adds, so no lookup
//! reaches them. `check_components!` on `EncoderComponent: FooBar` fails. The tool reports "missing
//! wiring for `EncoderComponent` on `App`", with a help to add `open EncoderComponent;`. It does
//! not propose to wire the component, since that entry would conflict with the `open` statement.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E113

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
        format!("{}", value.0)
    }
}
#[cgp_impl(new EncodeBar)]
impl Encoder<Bar> {
    fn encode(&self, value: &Bar) -> String {
        value.0.clone()
    }
}

pub struct App;
delegate_components! {
    App {
        @EncoderComponent.Foo: EncodeFoo,
        @EncoderComponent.Bar: EncodeBar,
        @EncoderComponent.FooBar: UseDispatch,
    }
}
check_components! { App { EncoderComponent: FooBar, } }
fn main() {}
