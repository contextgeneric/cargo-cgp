//! Two providers that lack a component's `HasErrorType` requirement, one of which uses the type.
//!
//! `GreetOrFail` writes `Self::Error` without importing it. That use is `[CGP-E035]`, whose import
//! also meets the requirement, so the tool leaves out the requirement for that provider.
//! `GreetHello` does not use the type, so nothing else explains its error, and the tool reports the
//! requirement as `[CGP-E036]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E035 CGP-E036

use cgp::prelude::*;

#[cgp_component(Greeter)]
#[extend(HasErrorType)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetOrFail)]
impl Greeter {
    fn greet(&self) {
        let _error: Option<Self::Error> = None;
    }
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

fn main() {}
