//! Calls on a context whose table has a key that a `use` item misspells.
//!
//! The output must show the error on the import alone. The key does not resolve in the table
//! either, which rustc does not report again. Both calls fail for this reason, and a `[CGP-E020]`
//! would be false.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E020

use cgp::prelude::*;

pub mod waving {
    use cgp::prelude::*;

    #[cgp_component(Waver)]
    pub trait CanWave {
        fn wave(&self);
    }

    #[cgp_impl(new WaveHand)]
    impl Waver {
        fn wave(&self) {}
    }
}

use waving::{CanWave, WaveHand, WaverComponen};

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
    App.wave();
}
