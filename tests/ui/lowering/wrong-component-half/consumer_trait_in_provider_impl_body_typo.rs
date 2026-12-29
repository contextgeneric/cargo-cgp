//! A typo in the body of a `#[cgp_impl]` that names the consumer trait shows beside the mistake.
//!
//! The consumer trait in the header is `[CGP-E032]`. It also gives an `E0425` of its own, on the
//! component's key that the macro derives from the trait's name, and the tool drops that one. The
//! misspelled `undefined_name` is another mistake, and its `E0425` stays.
//!
//! CGP error class:
//! <https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md>.

//@quality: acceptable
//@codes: CGP-E032

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl CanGreet {
    fn greet(&self) {
        println!("{}", undefined_name);
    }
}

fn main() {}
