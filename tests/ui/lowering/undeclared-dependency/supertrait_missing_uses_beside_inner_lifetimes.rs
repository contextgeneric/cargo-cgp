//! A requirement over every lifetime whose argument is a function type with a `for<'a>` of its own.
//!
//! `#[uses(for<'b> TagFor<for<'a> fn(&'b u8, &'a u8)>)]` declares the trait for a `'b` that is
//! `'static`, as `GreetFixed` needs it. No `'b` gives `for<'a> fn(&'a u8, &'a u8)`, since the
//! function type alone knows its `'a`. The tool loses rustc's error on that bound beside the
//! `[CGP-E036]` for `GreetSame`, and nothing else names it. For `GreetDeclared`, the error stays.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/hidden-root-cause.md

//@quality: hidden
//@codes: CGP-E036

use cgp::prelude::*;

pub trait TagFor<T> {}

pub struct Fixed<T: TagFor<for<'a> fn(&'static u8, &'a u8)>>(pub T);

pub struct Same<T: TagFor<for<'a> fn(&'a u8, &'a u8)>>(pub T);

#[cgp_component(Greeter)]
#[extend(for<'b> TagFor<for<'a> fn(&'b u8, &'a u8)>)]
pub trait CanGreet {
    type Output;

    fn greet(&self);
}

#[cgp_impl(new GreetFixed)]
impl Greeter {
    type Output = Option<Fixed<Self>>;

    fn greet(&self) {}
}

#[cgp_impl(new GreetSame)]
impl Greeter {
    type Output = Option<Same<Self>>;

    fn greet(&self) {}
}

#[cgp_impl(new GreetDeclared)]
#[uses(for<'b> TagFor<for<'a> fn(&'b u8, &'a u8)>)]
impl Greeter {
    type Output = Option<Same<Self>>;

    fn greet(&self) {}
}

fn main() {}
