//! A `#[cgp_impl]` header that names the consumer trait, written by a macro of the program.
//!
//! `define_greeter!` writes the whole impl. The tool takes only a header whose trait the program
//! wrote at that place, because every impl that a CGP macro generates holds one that it did not.
//! This header therefore keeps rustc's burst of errors on the generated code.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

macro_rules! define_greeter {
    ($provider:ident) => {
        #[cgp_impl(new $provider)]
        impl CanGreet {
            fn greet(&self) {}
        }
    };
}

define_greeter!(GreetHello);

fn main() {}
