//! A call of a function that requires a consumer trait of its argument, beside a misspelled key.
//!
//! The output must show the error on the key alone. `GreeterComponent` has a provider that is
//! right, and the overflow on `App: CanGreet` only follows from the key of the component that it
//! requires.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E042

use cgp::prelude::*;

#[cgp_component(Waver)]
pub trait CanWave {
    fn wave(&self);
}

#[cgp_impl(new WaveHand)]
impl Waver {
    fn wave(&self) {}
}

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetByWave)]
#[uses(CanWave)]
impl Greeter {
    fn greet(&self) {
        self.wave();
    }
}

pub struct App;

delegate_components! {
    App {
        WaverComponen: WaveHand,
        GreeterComponent: GreetByWave,
    }
}

pub fn run<Context: CanGreet>(context: &Context) {
    context.greet();
}

fn main() {
    run(&App);
}
