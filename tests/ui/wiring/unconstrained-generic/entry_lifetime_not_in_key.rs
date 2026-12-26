//! A per-entry lifetime that only the provider uses: `<'a> GreeterComponent: GreetRef<'a>`.
//!
//! The entry lowers to an impl whose associated `Delegate` names `'a`, so rustc rejects the
//! lifetime as unconstrained, with an `E0207` whose suggestion adds it to `Person`. The tool's
//! `[CGP-E019]` asks for one lifetime in the entry instead.
//!
//! CGP error class: unconstrained generic (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unconstrained-generic.md).

//@quality: acceptable
//@codes: CGP-E019

use core::marker::PhantomData;

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub struct GreetRef<'a>(pub PhantomData<&'a ()>);

#[cgp_provider]
impl<'a, Context> Greeter<Context> for GreetRef<'a> {
    fn greet(_context: &Context) {}
}

pub struct Person;

delegate_components! {
    Person {
        <'a> GreeterComponent: GreetRef<'a>,
    }
}

fn main() {}
