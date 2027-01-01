//! A call of a component whose provider requires another one, which has a misspelled key.
//!
//! The output must show the error on the key alone. `GreeterComponent` has one entry, and its
//! provider is right, so a `[CGP-E020]` on the call would be false.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E020 CGP-E042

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

fn main() {
    App.greet();
}
