//! A call through an aggregate provider whose table has a misspelled key.
//!
//! The output must show the error on the key alone. `Parts` gives `GreeterComponent` a provider
//! that is right, so a `[CGP-E020]` on the call would be false.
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

delegate_components! {
    new Parts {
        WaverComponen: WaveHand,
        GreeterComponent: GreetByWave,
    }
}

pub struct App;

delegate_components! {
    App {
        [GreeterComponent, WaverComponent]: Parts,
    }
}

fn main() {
    App.greet();
}
