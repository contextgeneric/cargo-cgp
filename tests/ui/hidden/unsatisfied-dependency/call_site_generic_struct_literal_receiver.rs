//! A `#[cgp_fn]` method called on a literal of a generic context whose path writes no arguments,
//! on a context that lacks the field the method reads.
//!
//! `main` calls `App { value: 1_u32 }.next_port()`. The literal's path leaves `App`'s parameter
//! out, so the call-site anchor takes it from the field's value and types the receiver as
//! `App<u32>`. `next_port` reads `#[implicit] port: u16`, which `App<u32>` lacks. The block
//! leads with ``[CGP-E003] missing field `port` on `App<u32>` ``.
//!
//! CGP error class: unsatisfied dependency, hidden (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/hidden/unsatisfied-dependency.md).

//@quality: acceptable
//@codes: CGP-E003 CGP-E104 CGP-E110

use cgp::prelude::*;

#[cgp_fn]
pub fn next_port(&self, #[implicit] port: u16) -> u16 {
    port + 1
}

#[derive(HasField)]
pub struct App<T> {
    pub value: T,
}

fn main() {
    let _ = App { value: 1_u32 }.next_port();
}
