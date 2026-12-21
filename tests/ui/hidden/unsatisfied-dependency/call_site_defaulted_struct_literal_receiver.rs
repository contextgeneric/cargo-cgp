//! A `#[cgp_fn]` method called on a literal of a generic context whose parameter has a default,
//! on a context that lacks the field the method reads.
//!
//! `App<T = u32>` declares a default, and `main` calls `App { value: 1_u64 }.next_port()`. The
//! literal's path writes no argument, so typeck infers `T` from the field's value, not from the
//! default. The call-site anchor does the same and types the receiver as `App<u64>`. `next_port`
//! reads `#[implicit] port: u16`, which `App<u64>` lacks. The block leads with
//! ``[CGP-E003] missing field `port` on `App<u64>` ``.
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
pub struct App<T = u32> {
    pub value: T,
}

fn main() {
    let _ = App { value: 1_u64 }.next_port();
}
