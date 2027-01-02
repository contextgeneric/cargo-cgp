//! A `#[cgp_fn]` method called on a dereferenced reference to a context that lacks the field it
//! reads.
//!
//! `app` is bound by `let` to `&App { … }`, and `main` calls `(*app).next_port()`. The call-site
//! anchor reads the receiver through the dereference, the binding's initializer, and the reference
//! to the struct literal, so it types the receiver as `App`. `next_port` reads
//! `#[implicit] port: u16`, which `App` lacks. The tool leads with
//! ``[CGP-E003] missing field `port` on `App` ``.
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
    pub title: String,
}

fn main() {
    let app = &App {
        title: "main".to_owned(),
    };
    let _ = (*app).next_port();
}
