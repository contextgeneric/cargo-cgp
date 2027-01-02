//! Wiring keys that only point at a component, on contexts that are then called.
//!
//! `Person` wires `CanGreetComponent`, guessed from the consumer trait `CanGreet`, whose component
//! is `GreeterComponent`. That key is `[CGP-E042]`. `Robot` wires `WaverComponent`, which the
//! modules `left` and `right` each define and nothing imports, so the key keeps rustc's `E0425`
//! with both imports. Each call overflows (`E0275`) only because the entry has no key, so the tool
//! drops the error for each component that the key can mean.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E042

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

pub mod left {
    use cgp::prelude::*;

    #[cgp_component(Waver)]
    pub trait CanWaveLeft {
        fn wave_left(&self);
    }

    #[cgp_impl(new WaveLeft)]
    impl Waver {
        fn wave_left(&self) {}
    }
}

pub mod right {
    use cgp::prelude::*;

    #[cgp_component(Waver)]
    pub trait CanWaveRight {
        fn wave_right(&self);
    }
}

pub struct Person;

delegate_components! {
    Person {
        CanGreetComponent: GreetHello,
    }
}

pub struct Robot;

delegate_components! {
    Robot {
        WaverComponent: left::WaveLeft,
    }
}

fn main() {
    use left::CanWaveLeft;
    use right::CanWaveRight;

    Person.greet();
    Robot.wave_left();
    Robot.wave_right();
}
