//! A call of a component that a joined namespace wires, beside a misspelled key.
//!
//! The output must show the error on the key alone. The namespace gives `GreeterComponent` a
//! provider that is right. It has no entry for `WaverComponent`, which this provider requires,
//! although the impl that joins the namespace fits every key.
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

cgp_namespace! {
    new GreetingNamespace {
        GreeterComponent: GreetByWave,
    }
}

pub struct App;

delegate_components! {
    App {
        namespace GreetingNamespace;

        WaverComponen: WaveHand,
    }
}

fn main() {
    App.greet();
}
