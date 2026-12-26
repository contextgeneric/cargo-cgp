//! Providers that lack a requirement of their component for `Send`, `Iterator`, or `Display`.
//!
//! These traits give their errors a message of their own, such as "`__Context__` cannot be sent
//! between threads safely". The tool looks for the bound in the message, so it leaves them,
//! although `#[uses]` for the trait is the fix.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: none

use core::fmt::Display;

use cgp::prelude::*;

#[cgp_component(Runner)]
#[extend(Send)]
pub trait CanRun {
    fn run(&self);
}

#[cgp_impl(new RunNothing)]
impl Runner {
    fn run(&self) {}
}

#[cgp_component(Counter)]
#[extend(Iterator<Item = u8>)]
pub trait CanCount {
    fn count_all(&self);
}

#[cgp_impl(new CountNothing)]
impl Counter {
    fn count_all(&self) {}
}

#[cgp_component(Printer)]
#[extend(Display)]
pub trait CanPrint {
    fn print(&self);
}

#[cgp_impl(new PrintNothing)]
impl Printer {
    fn print(&self) {}
}

fn main() {}
