//! Providers that declare none of a component's three requirements, two traits and an abstract
//! type.
//!
//! `GreetHello` gets one `[CGP-E036]` that lists all three in the component's order, with a help
//! for the traits and one for the type. `GreetOrFail` also writes `Self::Error`, and `LoadNothing`,
//! for a second component, the bare `Error`. Each of those uses is a `[CGP-E035]`, whose import
//! meets the requirement too, so their `[CGP-E036]` leaves the type out.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E035 CGP-E036

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

#[cgp_auto_getter]
pub trait HasAge {
    fn age(&self) -> &u8;
}

#[cgp_component(Greeter)]
#[extend(HasName, HasAge, HasErrorType)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

#[cgp_impl(new GreetOrFail)]
impl Greeter {
    fn greet(&self) {
        let _error: Option<Self::Error> = None;
    }
}

#[cgp_component(Loader)]
#[extend(HasName)]
#[use_type(HasErrorType.Error)]
pub trait CanLoad {
    fn load(&self) -> Result<String, Error>;
}

#[cgp_impl(new LoadNothing)]
impl Loader {
    fn load(&self) -> Result<String, Error> {
        Ok(String::new())
    }
}

fn main() {}
