//! A `#[check_providers]` check of two components, one of which requires a component with a
//! misspelled key.
//!
//! The output must show the error on the key alone. `GreetAndPart` is right for both components.
//! The overflow is on the entry of `ParterComponent`, and it only follows from the key. Both
//! entries are at one place, so the tool has to find the one that the overflow is about.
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

#[cgp_component(Parter)]
pub trait CanPart {
    fn part(&self);
}

pub struct GreetAndPart;

#[cgp_impl(GreetAndPart)]
impl Greeter {
    fn greet(&self) {}
}

#[cgp_impl(GreetAndPart)]
#[uses(CanWave)]
impl Parter {
    fn part(&self) {
        self.wave();
    }
}

pub struct App;

delegate_components! {
    App {
        WaverComponen: WaveHand,
        GreeterComponent: GreetAndPart,
        ParterComponent: GreetAndPart,
    }
}

check_components! {
    #[check_providers(GreetAndPart)]
    App {
        GreeterComponent,
        ParterComponent,
    }
}

fn main() {}
