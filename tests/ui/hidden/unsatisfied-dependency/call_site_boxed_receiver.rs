//! A `#[cgp_fn]` method called on a dereferenced `Box` of a context that lacks the field it
//! reads.
//!
//! `app` is a `Box<App>`, and `main` calls `(*app).next_port()`. The call-site anchor types the
//! dereference as the box's content, `App`. `next_port` reads `#[implicit] port: u16`, which
//! `App` lacks. The block leads with ``[CGP-E003] missing field `port` on `App` ``.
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
    let app: Box<App> = Box::new(App {
        title: "main".to_owned(),
    });
    let _ = (*app).next_port();
}
