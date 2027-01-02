//! A component whose module the wiring cannot see, so its declaration has no path that a `use`
//! there could name.
//!
//! The parent of the private module re-exports `Greeter` with its key, so `rustc` knows a path that
//! works. It re-exports the traits of `Waver` without the key, which nothing can import then. The
//! body of a function holds the third component. The two headers name `Welcomer` under another name
//! and through a module without its key. `inside` can see the private module, so the path of the
//! declaration is right there.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E041 CGP-E070

use cgp::prelude::*;

pub mod parts {
    mod private {
        use cgp::prelude::*;

        #[cgp_component(Greeter)]
        pub trait CanGreet {
            fn greet(&self);
        }

        #[cgp_impl(new GreetHello)]
        impl Greeter {
            fn greet(&self) {}
        }

        #[cgp_component(Welcomer)]
        pub trait CanWelcome {
            fn welcome(&self);
        }

        #[cgp_component(Waver)]
        pub trait CanWave {
            fn wave(&self);
        }

        #[cgp_impl(new WaveHand)]
        impl Waver {
            fn wave(&self) {}
        }
    }

    pub use private::{CanGreet, GreetHello, Greeter, GreeterComponent};
    pub use private::{CanWave, WaveHand, Waver};
    pub use private::{CanWelcome, Welcomer, WelcomerComponent};

    pub mod inside {
        use cgp::prelude::*;

        pub struct Insider;

        delegate_components! {
            Insider {
                WaverComponent: super::WaveHand,
            }
        }
    }
}

pub fn in_a_body() {
    #[cgp_component(Jumper)]
    pub trait CanJump {
        fn jump(&self);
    }
}

pub mod facade {
    pub use crate::parts::Welcomer;
}

pub mod keys {
    use cgp::prelude::*;

    use crate::parts::{GreetHello, WaveHand};

    pub struct App;

    delegate_components! {
        App {
            GreeterComponent: GreetHello,
            WaverComponent: WaveHand,
            JumperComponent: GreetHello,
        }
    }
}

pub mod headers {
    use cgp::prelude::*;

    use crate::parts::Welcomer as W;

    #[cgp_impl(new WelcomeByAnotherName)]
    impl W {
        fn welcome(&self) {}
    }

    #[cgp_impl(new WelcomeThroughFacade)]
    impl crate::facade::Welcomer {
        fn welcome(&self) {}
    }
}

fn main() {}
