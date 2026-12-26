//! A wiring cycle reached by a method call, whose consumer trait rustc names by its module.
//!
//! `legacy` declares another trait named `CanGreet`, so the overflow's message names the
//! requirement `Person: greeting::CanGreet`. The tool reads the trait's own name from that path to
//! find the call's consumer trait. The block is the `[CGP-E020]` that `use_context_cycle_call`
//! gives for a trait named alone, with the trait's module in the headline and in the `help`.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).

//@quality: acceptable
//@codes: CGP-E020

use cgp::core::component::UseContext;
use cgp::prelude::*;

pub mod greeting {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self);
    }
}

pub mod legacy {
    pub trait CanGreet {}
}

use greeting::{CanGreet, GreeterComponent};

pub struct Person;

delegate_components! {
    Person {
        GreeterComponent: UseContext,
    }
}

fn main() {
    Person.greet();
}
