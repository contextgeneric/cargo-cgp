//! A provider with a parameter whose impl lacks `#[cgp_provider]`, wired and checked.
//!
//! The impl is `[CGP-E039]`, on `GreetWith`. The check of `GreetWith<u32>` fails for that alone, so
//! the tool drops it.
//!
//! CGP error class: provider impl without the macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/provider-impl-without-macro.md).

//@quality: acceptable
//@codes: CGP-E039

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub struct GreetWith<T>(pub T);

impl<Context, T> Greeter<Context> for GreetWith<T> {
    fn greet(_context: &Context) {}
}

pub struct App;

delegate_components! {
    App {
        GreeterComponent: GreetWith<u32>,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

fn main() {}
