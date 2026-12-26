//! Providers whose header gives the component an associated type, `<u8 as HasOutput>::Output`, and
//! that lack the `TagFor<Item>` of the component.
//!
//! rustc resolves the associated type before it reports the bound, so its error is on
//! `TagFor<u16>`. The `[CGP-E036]` recognizes that bound as the requirement, and writes the type as
//! the header does.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E036

use cgp::prelude::*;

pub trait TagFor<Item> {
    fn tag(&self) -> u8;
}

pub trait HasOutput {
    type Output;
}

impl HasOutput for u8 {
    type Output = u16;
}

#[cgp_component(Greeter)]
#[extend(TagFor<Item>)]
pub trait CanGreet<Item> {
    fn greet(&self);
}

#[cgp_impl(new GreetOutput)]
impl Greeter<<u8 as HasOutput>::Output> {
    fn greet(&self) {}
}

pub type Outputs = Vec<<u8 as HasOutput>::Output>;

#[cgp_impl(new GreetOutputs)]
impl Greeter<Outputs> {
    fn greet(&self) {}
}

fn main() {}
