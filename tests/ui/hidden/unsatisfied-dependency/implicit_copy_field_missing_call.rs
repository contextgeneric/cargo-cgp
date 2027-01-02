//! A bare owned `#[implicit]` argument of a `Copy` type whose field the context lacks, reached by a
//! method call.
//!
//! `next_port` reads `#[implicit] port: u16`, which copies the field through `CopyField`'s
//! `ValueGetter`. `App` has no `port` field, and `main` calls `app.next_port()` without a check.
//! The tool leads with ``[CGP-E003] missing field `port` on `App` ``. Its tree passes through
//! `CopyField`'s `ValueGetter` and `UseContext`'s `FieldGetter` to the `[CGP-E110]` leaf, rather
//! than stopping at a `Copy` bound. The help says to add the field.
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
pub struct App {
    pub host: String,
}

fn main() {
    let app = App {
        host: "localhost".to_owned(),
    };
    let _ = app.next_port();
}
