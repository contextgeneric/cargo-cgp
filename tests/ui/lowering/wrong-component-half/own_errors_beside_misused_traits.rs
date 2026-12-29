//! Mistakes of the author's own in providers that also name a consumer trait where the provider
//! trait belongs.
//!
//! Each misused trait gets its `[CGP-E032]` or `[CGP-E034]`, and each other mistake its own error:
//! an unknown value, an unknown function, a bare `Error` without its import, and a type parameter
//! that nothing uses. The errors that follow from a wrong header alone stand on the name of its
//! trait, at the attribute, and on the methods, so nothing else in the impl is dropped with them. A
//! wrong trait in a bound gives none of these.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).

//@quality: acceptable
//@codes: CGP-E032 CGP-E034

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_component(Loader)]
#[use_type(HasErrorType.Error)]
pub trait CanLoad {
    fn load(&self) -> Result<String, Error>;
}

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_impl(new GreetHello)]
impl CanGreet {
    fn greet(&self) {
        // MISTAKE: neither name is known.
        println!("{}", nmae);
        missing_function();
    }
}

// MISTAKE: nothing uses `T`.
#[cgp_impl(new GreetGeneric)]
impl<T> CanGreet {
    fn greet(&self) {}
}

#[cgp_impl(new LoadNothing)]
impl CanLoad {
    // MISTAKE: `Error` needs `#[use_type(HasErrorType.Error)]`.
    fn load(&self) -> Result<String, Error> {
        Ok(String::new())
    }
}

#[cgp_impl(new ScaledArea<Inner>)]
#[use_provider(Inner: CanCalculateArea)]
impl<Inner> AreaCalculator {
    fn area(&self) -> f64 {
        let base = 1.0;
        // MISTAKE: `bsae` is a misspelled `base`.
        bsae * 2.0
    }
}

fn main() {}
