//! A `#[cgp_fn]` method called on the result of a generic function whose output is a projection, on
//! a context that lacks the field the method reads.
//!
//! `pick<H: Hold>` returns `H::Item`, and `Holder<S>` gives `Item = S`. `main` calls
//! `pick(Holder(App { … })).next_port()`. The call-site anchor unifies the argument with `pick`'s
//! input and normalizes the output, so it types the receiver as `App`. `next_port` reads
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

pub trait Hold {
    type Item;

    fn take(self) -> Self::Item;
}

pub struct Holder<S>(pub S);

impl<S> Hold for Holder<S> {
    type Item = S;

    fn take(self) -> S {
        self.0
    }
}

pub fn pick<H: Hold>(holder: H) -> H::Item {
    holder.take()
}

fn main() {
    let _ = pick(Holder(App {
        title: "main".to_owned(),
    }))
    .next_port();
}
