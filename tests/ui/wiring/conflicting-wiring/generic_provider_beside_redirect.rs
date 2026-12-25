//! An opened component that a generic context also wires directly, to a provider named by the
//! context's parameter.
//!
//! `Kiosk<T>` opens `GreeterComponent` and wires it to `GreetWith<T>`. The tool reports
//! `[CGP-E013]` without its `help`, since the provider names a generic parameter.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E013

use core::marker::PhantomData;

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

pub struct GreetWith<T>(pub PhantomData<T>);

#[cgp_provider]
impl<Context, T> Greeter<Context> for GreetWith<T> {
    fn greet(_context: &Context) -> String {
        "hi".to_owned()
    }
}

pub struct Kiosk<T>(pub T);

// MISTAKE: the table opens the component and wires it too.
delegate_components! {
    <T> Kiosk<T> {
        open GreeterComponent;

        GreeterComponent: GreetWith<T>,
    }
}

fn main() {}
