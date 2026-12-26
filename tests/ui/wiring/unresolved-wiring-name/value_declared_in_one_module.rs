//! Entries that a macro of the program writes in two modules, with a value that one of them has.
//!
//! The entries share the place in the macro's body. In `mall`, `GreetAround` is not imported, so
//! rustc's `E0425` stays with its import, and the overflow (`E0275`) of the call on `Mall` is
//! dropped as its consequence. In `shop`, the name resolves to a provider that leads back to
//! itself. The error on the name does not explain that cycle, so the tool keeps its `[CGP-E020]`.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E020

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
