//! Names that do not resolve in an `@`-path, in the positions beside a segment of its own.
//!
//! `GreeterComponent` stands in two paths and is reported once, with its import. Two modules
//! declare a `FarewellComponent`, so the tool offers neither. A component inside a segment's
//! arguments, as in `Vec<WaverComponent>`, is a type that exists, so its error keeps rustc's
//! import. A type nested deeper, `Gone`, is `[CGP-E044]`. The tool does not look into a tuple, so
//! `Lost` keeps rustc's `E0425`.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E041 CGP-E044

use cgp::prelude::*;

pub mod parts {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self);
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) {}
    }

    #[cgp_component(Farewell)]
    pub trait CanLeave {
        fn leave(&self);
    }

    #[cgp_component(Waver)]
    pub trait CanWave {
        fn wave(&self);
    }
}

pub mod other {
    use cgp::prelude::*;

    #[cgp_component(Farewell)]
    pub trait CanPart {
        fn part(&self);
    }
}

use parts::GreetHello;

pub struct Twice;

delegate_components! {
    Twice {
        @app.GreeterComponent: GreetHello,
        @web.GreeterComponent: GreetHello,
    }
}

pub struct Ambiguous;

delegate_components! {
    Ambiguous {
        @app.FarewellComponent: GreetHello,
    }
}

pub struct Nested;

delegate_components! {
    Nested {
        @app.Vec<WaverComponent>: GreetHello,
        @web.Vec<Vec<Gone>>: GreetHello,
        @tui.(Lost, u32): GreetHello,
    }
}

fn main() {}
