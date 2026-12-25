//! Providers whose components require a trait with a lifetime of the context, `CanBorrow<'a>` and
//! `for<'b> CanBorrow<'b>`.
//!
//! The tool reports the first as `[CGP-E036]` and writes the lifetime as the provider names it,
//! `'text`. rustc's message on the second starts with the `for<'b>` binder, which the tool does not
//! look for, so its `E0277` stays.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E036

use cgp::prelude::*;

pub trait CanBorrow<'a> {
    fn borrow_text(&self) -> &'a str;
}

#[cgp_component(Greeter)]
#[extend(CanBorrow<'a>)]
pub trait CanGreet<'a> {
    fn greet(&self, text: &'a str);
}

#[cgp_impl(new GreetHello)]
impl<'text> Greeter<'text> {
    fn greet(&self, _text: &'text str) {}
}

#[cgp_component(Waver)]
#[extend(for<'b> CanBorrow<'b>)]
pub trait CanWave {
    fn wave(&self);
}

#[cgp_impl(new WaveHello)]
impl Waver {
    fn wave(&self) {}
}

fn main() {}
