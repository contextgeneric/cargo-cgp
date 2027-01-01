//! A component wired to `UseContext`, reached by a call of a function that requires its consumer
//! trait.
//!
//! The output must show a `[CGP-E020]` on the argument, with a `help` that names `UseContext`.
//! The program has the cycle of `use_context_cycle_call`, and only its use differs.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: acceptable
//@codes: CGP-E020

use cgp::core::component::UseContext;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub struct App;

delegate_components! {
    App {
        GreeterComponent: UseContext,
    }
}

pub fn run<Context: CanGreet>(context: &Context) {
    context.greet();
}

fn main() {
    run(&App);
}
