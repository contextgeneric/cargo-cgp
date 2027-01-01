//! A lookup that grows at each step, reached by a call of a function that requires a consumer
//! trait.
//!
//! The output must show a `[CGP-E021]` on the argument. `GreetByShow` requires `CanShow<u8>`,
//! and `ShowNested` requires `CanShow<Vec<T>>` to show `T`, so the lookup never ends.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: acceptable
//@codes: CGP-E021

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: &T);
}

#[cgp_impl(new ShowNested)]
#[uses(CanShow<Vec<T>>)]
impl<T> Shower<T> {
    fn show(&self, _value: &T) {}
}

#[cgp_impl(new GreetByShow)]
#[uses(CanShow<u8>)]
impl Greeter {
    fn greet(&self) {
        self.show(&1);
    }
}

pub struct App;

delegate_components! {
    App {
        GreeterComponent: GreetByShow,
        ShowerComponent: ShowNested,
    }
}

pub fn run<Context: CanGreet>(context: &Context) {
    context.greet();
}

fn main() {
    run(&App);
}
