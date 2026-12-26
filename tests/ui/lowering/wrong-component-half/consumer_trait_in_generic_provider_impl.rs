//! A `#[cgp_impl]` header that names the consumer trait, for a provider with a parameter that is
//! wired and called.
//!
//! The header is `[CGP-E032]`. The call fails only because `GreetWith<u32>` does not implement the
//! provider trait, a consequence of the header, so the tool drops it.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).

//@quality: acceptable
//@codes: CGP-E032

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetWith<T>)]
impl<T> CanGreet {
    fn greet(&self) {}
}

pub struct App;

delegate_components! {
    App {
        GreeterComponent: GreetWith<u32>,
    }
}

fn main() {
    App.greet();
}
