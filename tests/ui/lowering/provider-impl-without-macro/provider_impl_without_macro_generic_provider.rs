//! A provider with a parameter whose impl lacks `#[cgp_provider]`, wired and checked.
//!
//! The impl is `[CGP-E039]`, on `GreetWith`. The tool drops a check that restates it by the
//! provider's name as rustc prints it, and the check names `GreetWith<u32>`. That failure therefore
//! stays, as the `[CGP-E002]` of the text rewrite.
//!
//! CGP error class: provider impl without the macro (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/provider-impl-without-macro.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E002 CGP-E039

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
