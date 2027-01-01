//! A misspelled key on a context with a parameter, beside an entry that wires the component for one
//! argument.
//!
//! `Shop<u32>` has an entry of its own, so its call compiles. The call on `Shop<u8>` overflows
//! (`E0275`) only because of the misspelled key. The wiring of `Shop<u8>` ends at that key and has
//! no cycle, so the tool drops the overflow and shows the `[CGP-E042]` alone.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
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
