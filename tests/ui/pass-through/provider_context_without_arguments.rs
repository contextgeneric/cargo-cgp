//! A `#[cgp_impl]` names a concrete context without its generic argument, and two of its methods
//! take `&self`. Each `E0107` must be on the name in the header of the `impl`, which rustc reports
//! for both impls that the macro writes. The macro also writes the type of the context for each
//! receiver, and those copies must not report the error at the `&self`.
//!
//! CGP error class: none; plain Rust the tool passes through.

//@rewrites-falsely: the tool prints once the error that rustc repeats at one place

use cgp::prelude::*;

pub struct Holder<T>(pub T);

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> u8;

    fn greet_again(&self) -> u8;
}

#[cgp_impl(new GreetHolder)]
impl Greeter for Holder {
    fn greet(&self) -> u8 {
        1
    }

    fn greet_again(&self) -> u8 {
        2
    }
}

fn main() {}
