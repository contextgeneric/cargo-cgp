//! Names in the value of an entry that are declared elsewhere, on contexts that are then used.
//!
//! `GreetHello` and `Square` are not imported, so each keeps the `E0425` with rustc's import, and
//! `FarewellComponent` is `[CGP-E041]`. The entry of each context leaves the component unusable all
//! the same. The tool expects the overflow (`E0275`) that rustc then reports on a call or a check
//! whatever it does with the name, and drops the three.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E041

use cgp::prelude::*;

pub mod parts {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self);
    }

    #[cgp_component(Farewell)]
    pub trait CanLeave {
        fn leave(&self);
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) {}
    }

    pub struct Square;
}

use parts::{CanGreet, GreeterComponent};

pub struct ByProvider;

delegate_components! {
    ByProvider {
        GreeterComponent: GreetHello,
    }
}

pub struct ByComponent;

delegate_components! {
    ByComponent {
        GreeterComponent => @app.FarewellComponent,
        @app.FarewellComponent: parts::GreetHello,
    }
}

pub struct ByType;

delegate_components! {
    ByType {
        GreeterComponent => @app.Square,
        @app.Square: parts::GreetHello,
    }
}

check_components! {
    ByComponent {
        GreeterComponent,
    }
}

check_components! {
    ByType {
        GreeterComponent,
    }
}

fn main() {
    ByProvider.greet();
}
