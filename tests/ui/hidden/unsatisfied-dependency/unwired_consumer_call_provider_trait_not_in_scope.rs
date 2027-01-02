//! A consumer method called on a context that wires nothing, where the provider trait is not
//! imported.
//!
//! The component `Greeter` is not wired on `App`. rustc says that no method is found, and asks to
//! implement `Greeter`. The output must name the missing wiring, as it does where `Greeter` is
//! imported too.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E001 CGP-E101 CGP-E113

pub mod greeting {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self);
    }
}

pub struct App;

fn main() {
    use greeting::CanGreet;

    App.greet();
}
