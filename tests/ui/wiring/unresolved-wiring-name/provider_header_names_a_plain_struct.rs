//! A provider header whose derived component name is a struct of the program without parameters.
//!
//! The key of `AreaCalculator` is `AreaKey`, and the header derives `AreaCalculatorComponent`,
//! which is another struct. The key of `Greeter` has the derived name, but the module of the
//! provider declares a struct of that name too. Nothing is unresolved, so rustc reports only that
//! the provider lacks an `IsProviderFor` impl for the real key. The tool never says that the
//! attribute has to name that key. For `GreetHello` it says that the impl lacks `#[cgp_provider]`,
//! which stands above it.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E002 CGP-E039

use cgp::prelude::*;

#[cgp_component {
    name: AreaKey,
    provider: AreaCalculator,
}]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

pub struct AreaCalculatorComponent;

// MISTAKE: the header derives `AreaCalculatorComponent`, where the key is `AreaKey`.
#[cgp_impl(new UnitArea)]
impl AreaCalculator {
    fn area(&self) -> f64 {
        1.0
    }
}

pub mod greeting {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self);
    }
}

pub mod providers {
    use cgp::prelude::*;

    use crate::greeting::Greeter;

    pub struct GreeterComponent;

    pub struct GreetHello;

    // MISTAKE: the header derives the `GreeterComponent` of this module.
    #[cgp_provider]
    impl<Context> Greeter<Context> for GreetHello {
        fn greet(_context: &Context) {}
    }
}

pub struct ShowArea;

// The attribute names the key, so the struct of the derived name does no harm.
#[cgp_impl(ShowArea: AreaKey)]
impl AreaCalculator {
    fn area(&self) -> f64 {
        2.0
    }
}

fn main() {}
