//! Entries that a macro of the program writes in two modules, with a value that one of them has.
//!
//! The entries share the place in the macro's body. In `shop`, `GreetAround` is imported, and it
//! leads back to itself, so the call on `Shop` is a cycle. In `mall`, the name does not resolve, so
//! the call on `Mall` overflows (`E0275`) only for that. The tool takes the error on the name for
//! the first entry's. It drops the cycle of `Shop`, and keeps the overflow of `Mall`.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: hidden
//@codes: none

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub mod parts {
    use cgp::prelude::*;

    use crate::{CanGreet, Greeter, GreeterComponent};

    #[cgp_impl(new GreetAround)]
    #[uses(CanGreet)]
    impl Greeter {
        fn greet(&self) {
            CanGreet::greet(self);
        }
    }
}

macro_rules! wire_value {
    ($context:ident) => {
        delegate_components! {
            $context {
                GreeterComponent: GreetAround,
            }
        }
    };
}

pub mod shop {
    use cgp::prelude::*;

    use crate::GreeterComponent;
    use crate::parts::GreetAround;

    pub struct Shop;

    wire_value!(Shop);
}

pub mod mall {
    use cgp::prelude::*;

    use crate::GreeterComponent;

    pub struct Mall;

    wire_value!(Mall);
}

fn main() {
    shop::Shop.greet();
    mall::Mall.greet();
}
