//! A call of a `#[cgp_fn]` that requires a component with a misspelled key.
//!
//! The output must show the error on the key alone. Nothing else is wrong, and the overflow on
//! `App: Greet` only follows from the key.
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

#[cgp_fn]
#[uses(CanWave)]
pub fn greet(&self) {
    self.wave();
}

pub struct App;

delegate_components! {
    App {
        WaverComponen: WaveHand,
    }
}

fn main() {
    App.greet();
}
