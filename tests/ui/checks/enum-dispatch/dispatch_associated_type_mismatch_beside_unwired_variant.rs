//! An enum dispatched through `UseDispatch` with two mistakes in its variants.
//!
//! `EncodeBar` gives another `Output` than `EncodeFoo`, the provider of the first variant's
//! payload, and no provider is wired for `Baz`. The tool lists both as root causes, each below the
//! variant that it is about.
//!
//! CGP error class: variant that dispatch cannot serve (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/enum-dispatch.md).

//@quality: acceptable
//@codes: CGP-E005 CGP-E101 CGP-E102 CGP-E103 CGP-E105 CGP-E113 CGP-E116

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(Encoder)]
#[derive_dispatch]
pub trait CanEncode<T> {
    type Output;

    fn encode(&self, #[dispatch] value: &T) -> Self::Output;
}

pub struct Foo;

pub struct Bar;

pub struct Baz;

#[derive(CgpData)]
pub enum FooBarBaz {
    Foo(Foo),
    Bar(Bar),
    Baz(Baz),
}

#[cgp_impl(new EncodeFoo)]
impl Encoder<Foo> {
    type Output = u8;

    fn encode(&self, _value: &Foo) -> u8 {
        0
    }
}

#[cgp_impl(new EncodeBar)]
impl Encoder<Bar> {
    type Output = u16;

    fn encode(&self, _value: &Bar) -> u16 {
        1
    }
}

pub struct App;

delegate_components! {
    App {
        open EncoderComponent;

        @EncoderComponent.Foo: EncodeFoo,
        @EncoderComponent.Bar: EncodeBar,
        @EncoderComponent.FooBarBaz: UseDispatch,
    }
}

check_components! {
    App {
        EncoderComponent: FooBarBaz,
    }
}

fn main() {}
