//! A wiring cycle of one of two consumer traits that have the same name and the same method.
//!
//! The output must show the `[CGP-E020]` on `second::CanGreet`, which loops. `first::CanGreet` is
//! wired well, and the call does not mean it. rustc's message has the path of the trait.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: hidden
//@codes: none

use cgp::core::component::UseContext;
use cgp::prelude::*;

pub mod first {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self);
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) {}
    }
}

pub mod second {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self);
    }
}

use second::CanGreet;

pub struct App;

delegate_components! {
    App {
        first::GreeterComponent: first::GreetHello,
        second::GreeterComponent: UseContext,
    }
}

fn main() {
    App.greet();
}
