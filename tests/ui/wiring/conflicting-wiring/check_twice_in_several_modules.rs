//! Check tables that share a check trait's name in two modules, and three of them in a third one.
//!
//! Each `E0428` gets its own `[CGP-E016]`, although all of them read alike: one in `first`, one in
//! `second`, and one for each later table in `third`. An error that went missing here would show
//! only once the one before it is fixed.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).

//@quality: acceptable
//@codes: CGP-E016

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

pub struct App;

delegate_components! {
    App {
        GreeterComponent: GreetHello,
    }
}

/// Writes one check table for `App`.
macro_rules! check_app {
    () => {
        check_components! {
            App {
                GreeterComponent,
            }
        }
    };
}

mod first {
    use super::*;

    check_components! {
        App {
            GreeterComponent,
        }
    }

    check_components! {
        App {
            GreeterComponent,
        }
    }
}

// The tables of the next two modules share one place, which is in the macro.
mod second {
    use super::*;

    check_app!();
    check_app!();
}

mod third {
    use super::*;

    check_app!();
    check_app!();
    check_app!();
}

fn main() {}
