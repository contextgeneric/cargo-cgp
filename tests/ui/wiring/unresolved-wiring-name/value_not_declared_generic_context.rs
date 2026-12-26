//! A wiring value that names no provider, on a context with a parameter and on one without.
//!
//! Each entry leaves its context unable to use the component, whose consumer trait another module
//! declares. The overflow (`E0275`) of a call or a check follows from the entry, so the tool drops
//! it. The entry of `App<T>` explains the one on `App<u32>` too.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E043

use cgp::prelude::*;

pub mod parts {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self);
    }
}

use parts::{CanGreet, GreeterComponent};

pub struct App<T>(pub T);

delegate_components! {
    <T> App<T> {
        GreeterComponent: GreetHi,
    }
}

pub struct Shop;

delegate_components! {
    Shop {
        GreeterComponent: GreetHi,
    }
}

check_components! {
    Shop {
        GreeterComponent,
    }
}

fn main() {
    App(1_u32).greet();
    Shop.greet();
}
