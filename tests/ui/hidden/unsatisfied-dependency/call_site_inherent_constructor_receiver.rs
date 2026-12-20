//! A `#[cgp_fn]` method called on the result of an inherent constructor, on a context that lacks
//! the field it reads.
//!
//! `main` calls `App::new().next_port()`. The call-site anchor types `App::new()` through
//! `App`'s inherent impl, as its declared output `App`. `next_port` reads
//! `#[implicit] port: u16`, which `App` lacks. The block leads with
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

impl App {
    pub fn new() -> Self {
        App {
            title: "main".to_owned(),
        }
    }
}

fn main() {
    let _ = App::new().next_port();
}
