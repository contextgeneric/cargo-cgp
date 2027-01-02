//! A component that requires two traits of one name, and one trait for two types of one name.
//!
//! The message writes each without its module, as `HasTag`, `HasTag`, `TagFor<Red>`, and
//! `TagFor<Red>`. A declaration in that form does not compile, so the tool gives no help. The
//! provider has to write `#[uses(one::HasTag, two::HasTag, TagFor<one::Red>, TagFor<two::Red>)]`.
//! The four are different requirements, so none of them may be left out as a repeat.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E036

use cgp::prelude::*;

pub mod one {
    pub struct Red;

    pub trait HasTag {}
}

pub mod two {
    pub struct Red;

    pub trait HasTag {}
}

pub trait TagFor<T> {}

#[cgp_component(Greeter)]
#[extend(one::HasTag, two::HasTag, TagFor<one::Red>, TagFor<two::Red>)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

fn main() {}
