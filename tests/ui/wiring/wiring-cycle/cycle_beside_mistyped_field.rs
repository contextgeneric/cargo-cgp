//! Two providers that need each other, one of which also reads a field of another type.
//!
//! `GreetByName` needs `CanDescribe`, and `DescribeByGreeting` needs `CanGreet`, so the wiring
//! loops. `GreetByName` also reads `volume` as a `u8`, which `App` declares as an `f32`. rustc
//! reports the field, and its text stays, since the tool finds the loop alone, which this error is
//! not about.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_component(Describer)]
pub trait CanDescribe {
    fn describe(&self) -> String;
}

#[cgp_impl(new GreetByName)]
#[uses(CanDescribe)]
impl Greeter {
    fn greet(&self, #[implicit] volume: u8) -> String {
        format!("{} at {volume}", self.describe())
    }
}

#[cgp_impl(new DescribeByGreeting)]
#[uses(CanGreet)]
impl Describer {
    fn describe(&self) -> String {
        self.greet()
    }
}

#[derive(HasField)]
pub struct App {
    pub volume: f32,
}

delegate_components! {
    App {
        GreeterComponent: GreetByName,
        DescriberComponent: DescribeByGreeting,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

fn main() {}
