//! A provider without the two requirements of its component, `HasName` and one over every lifetime,
//! `for<'b> CanBorrow<'b>`.
//!
//! The `[CGP-E036]` starts from the error on `HasName` and lists both. It writes the second without
//! its `for<'b>`, so the help asks for `CanBorrow<'b>`, whose lifetime the provider does not
//! declare. rustc's own error on that requirement stays beside it. `BowHello` has the attribute
//! that compiles, `#[uses(HasName, for<'b> CanBorrow<'b>)]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E036

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

pub trait CanBorrow<'a> {
    fn borrow_text(&self) -> &'a str;
}

#[cgp_component(Greeter)]
#[extend(HasName, for<'b> CanBorrow<'b>)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

#[cgp_impl(new BowHello)]
#[uses(HasName, for<'b> CanBorrow<'b>)]
impl Greeter {
    fn greet(&self) {}
}

fn main() {}
