//! Two providers that one call of a `macro_rules!` macro writes, each without the
//! `#[uses(HasName)]` its component requires.
//!
//! The two mistakes read alike and share a place, so rustc prints one error. The tool takes the
//! first provider at that place and names `GreetFirst`. Nothing names `GreetSecond`, which has the
//! same mistake.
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

#[cgp_component(Greeter)]
#[extend(HasName)]
pub trait CanGreet {
    fn greet(&self);
}

macro_rules! greeters {
    ($($provider:ident),*) => {
        $(
            #[cgp_impl(new $provider)]
            impl Greeter {
                fn greet(&self) {}
            }
        )*
    };
}

greeters!(GreetFirst, GreetSecond);

fn main() {}
