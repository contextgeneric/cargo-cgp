//! Traits in a wiring entry, in the place of a key, a value, or a segment of a path.
//!
//! A consumer trait as a key is `[CGP-E040]`, with its arguments as well. A provider trait or an
//! ordinary trait as a key is no consumer trait, and a consumer trait as a value or in a path is no
//! key. Each of these keeps rustc's `E0782`. Its suggestion of `dyn`, which only the value lacks,
//! does not fit a wiring entry.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E040

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea<Shape> {
    fn area(&self, shape: &Shape) -> f64;
}

pub trait Wave {
    fn wave(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

pub struct App;

delegate_components! {
    App {
        CanCalculateArea<u32>: GreetHello,
        Greeter: GreetHello,
        Wave: GreetHello,
        GreeterComponent: CanGreet,
        @app.CanGreet: GreetHello,
    }
}

fn main() {}
