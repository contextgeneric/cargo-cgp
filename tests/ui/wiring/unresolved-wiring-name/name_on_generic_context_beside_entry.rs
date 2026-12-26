//! A misspelled key on a context with a parameter, beside an entry that wires the component for one
//! argument.
//!
//! `Shop<u32>` has an entry of its own, so its call compiles. The overflow (`E0275`) on `Shop<u8>`
//! follows from the misspelled key alone. The tool keeps an overflow on a context that another
//! entry wires for some arguments, since it can be a cycle of that entry, and it does not tell the
//! arguments apart. So the overflow stays beside the `[CGP-E042]`.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E042

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

pub struct Shop<T>(pub T);

delegate_components! {
    <T> Shop<T> {
        GreeterComponet: GreetHello,
    }
}

delegate_components! {
    Shop<u32> {
        GreeterComponent: GreetHello,
    }
}

pub fn greet_shops(first: Shop<u32>, second: Shop<u8>) {
    first.greet();
    second.greet();
}

fn main() {}
