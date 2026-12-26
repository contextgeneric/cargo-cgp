//! `#[cgp_impl]` headers that name the consumer trait, for providers with parameters, on contexts
//! that do not meet the needs of the providers.
//!
//! Each header is `[CGP-E032]`. No context here has a field `name`, which `GreetNamed`,
//! `GreetWith<u8>`, and `ShowAny` read, and `String` is not `Copy` for `GreetCopied`, nor `Vec<u8>`
//! for `ShowCopied`. These mistakes stay once the headers are fixed. Each has a report of its own
//! but the last one, whose bound is on the component's parameter. The check of `Second` fails for
//! its header alone, and the tool drops it.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: hidden
//@codes: CGP-E001 CGP-E032 CGP-E101 CGP-E102 CGP-E110 CGP-E117

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_component(Shower)]
pub trait CanShow<Value> {
    fn show(&self, value: Value);
}

pub struct GreetNamed<'a, T, const N: usize>(pub &'a [T; N]);

#[cgp_impl(GreetNamed<'a, T, N>)]
impl<'a, T, const N: usize> CanGreet {
    fn greet(&self, #[implicit] name: &str) {
        println!("{name}");
    }
}

#[cgp_impl(new GreetCopied<T>)]
impl<T: Copy> CanGreet {
    fn greet(&self) {}
}

pub struct GreetWith<T>(pub T);

#[cgp_impl(GreetWith<u8>)]
impl CanGreet {
    fn greet(&self, #[implicit] name: &str) {
        println!("{name}");
    }
}

#[cgp_impl(GreetWith<u16>)]
impl CanGreet {
    fn greet(&self) {}
}

#[cgp_impl(new ShowAny)]
impl<Value> CanShow<Value> {
    fn show(&self, _value: Value, #[implicit] name: &str) {
        println!("{name}");
    }
}

#[cgp_impl(new ShowCopied)]
impl<Value: Copy> CanShow<Value> {
    fn show(&self, _value: Value) {}
}

pub struct Named;

delegate_components! {
    Named {
        GreeterComponent: GreetNamed<'static, u8, 3>,
        ShowerComponent: ShowAny,
    }
}

check_components! {
    Named {
        GreeterComponent,
        ShowerComponent: u8,
    }
}

pub struct Copied;

delegate_components! {
    Copied {
        GreeterComponent: GreetCopied<String>,
        ShowerComponent: ShowCopied,
    }
}

check_components! {
    Copied {
        GreeterComponent,
        ShowerComponent: Vec<u8>,
    }
}

pub struct First;

delegate_components! {
    First {
        GreeterComponent: GreetWith<u8>,
    }
}

check_components! {
    First {
        GreeterComponent,
    }
}

pub struct Second;

delegate_components! {
    Second {
        GreeterComponent: GreetWith<u16>,
    }
}

check_components! {
    Second {
        GreeterComponent,
    }
}

fn main() {}
