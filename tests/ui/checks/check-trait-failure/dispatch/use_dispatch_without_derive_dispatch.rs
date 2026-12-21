//! `UseDispatch` wired for a component that lacks `#[derive_dispatch]`.
//!
//! `#[derive_dispatch]` implements the provider trait for `UseDispatch`, and `CanEncode` lacks the
//! attribute. `@EncoderComponent.FooBar: UseDispatch` therefore names a provider that does not
//! implement `Encoder`. `check_components!` on `EncoderComponent: FooBar` fails. The tool reports
//! that `UseDispatch` is not a provider of `Encoder`. Its help adds `#[derive_dispatch]` to
//! `CanEncode`, with `#[dispatch]` on the value each method dispatches on.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E103 CGP-E115

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(Encoder)]
pub trait CanEncode<T> {
    fn encode(&self, value: &T) -> String;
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
        open EncoderComponent;
        @EncoderComponent.Foo: EncodeFoo,
        @EncoderComponent.Bar: EncodeBar,
        @EncoderComponent.FooBar: UseDispatch,
    }
}
check_components! { App { EncoderComponent: FooBar, } }
fn main() {}
