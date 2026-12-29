//! An ordinary trait with a general impl for a generic context and one for some instances of it.
//!
//! A context `App<Local, _>` has its own impl of each trait, which needs a `Printable` unit. The
//! general impl takes a `Copy` value, and `Local` is not one, so rustc accepts both. The two traits
//! differ in the order of their impls alone, and both blocks should name `Meter: Printable`. The
//! bound `Local: Copy` is no cause: with it, the two impls would overlap.
//!
//! CGP error class: check-trait failure (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/checks/check-trait-failure.md).

//@quality: usability
//@codes: CGP-E001 CGP-E101 CGP-E102 CGP-E104 CGP-E117

use cgp::prelude::*;

pub trait Printable {}

pub struct Local;

pub struct Meter;

pub struct App<Value, Unit> {
    pub value: Value,
    pub unit: Unit,
}

pub trait RenderOne {}

impl<Value: Copy, Unit> RenderOne for App<Value, Unit> {}

impl<Unit: Printable> RenderOne for App<Local, Unit> {}

pub trait RenderTwo {}

impl<Unit: Printable> RenderTwo for App<Local, Unit> {}

impl<Value: Copy, Unit> RenderTwo for App<Value, Unit> {}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetRendered)]
#[uses(RenderOne)]
impl Greeter {
    fn greet(&self) {}
}

#[cgp_component(Stopper)]
pub trait CanStop {
    fn stop(&self);
}

#[cgp_impl(new StopRendered)]
#[uses(RenderTwo)]
impl Stopper {
    fn stop(&self) {}
}

delegate_components! {
    <Value, Unit> App<Value, Unit> {
        GreeterComponent: GreetRendered,
        StopperComponent: StopRendered,
    }
}

check_components! {
    App<Local, Meter> {
        GreeterComponent,
        StopperComponent,
    }
}

fn main() {}
