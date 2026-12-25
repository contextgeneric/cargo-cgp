//! A wiring value that names no provider, on a context with a parameter and on one without.
//!
//! Each entry leaves its context unable to use the component, whose consumer trait another module
//! declares. The tool expects the overflow (`E0275`) of a call or a check by the context as the
//! entry writes it. It therefore drops the one that rustc reports on `Shop`, and keeps the one of
//! the call on `App<u32>`, since the entry is written for `App<T>`.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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
