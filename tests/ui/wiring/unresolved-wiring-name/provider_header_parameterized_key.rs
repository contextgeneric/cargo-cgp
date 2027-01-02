//! Provider headers whose derived name resolves to nothing, for a key with parameters and for a
//! trait that a module re-exports under another name.
//!
//! The keys of `AreaCalculator` and `Reader` take parameters, a lifetime among them, and no module
//! here imports either key. The `help` names the key by its path, with the arguments that the
//! header writes. `facade` re-exports `Greeter` as `Welcomer`, so rustc looks for
//! `WelcomerComponent` in that module. The name is wrong wherever it is looked up, so this too is
//! `[CGP-E070]`, and not a key that the module lacks.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E070

pub mod components {
    use cgp::prelude::*;

    #[cgp_component {
        name: AreaCalculatorComponent<Shape>,
        provider: AreaCalculator,
    }]
    pub trait CanCalculateArea<Shape> {
        fn area(&self, shape: &Shape) -> f64;
    }

    #[cgp_component {
        name: ReaderKey<'a, Source>,
        provider: Reader,
    }]
    pub trait CanRead<'a, Source> {
        fn read(&self, source: &'a Source) -> &'a str;
    }

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self);
    }
}

pub mod facade {
    pub use crate::components::Greeter as Welcomer;
}

pub mod type_parameter {
    use cgp::prelude::*;

    use crate::components::AreaCalculator;

    pub struct Square;

    #[cgp_impl(new SquareArea)]
    impl AreaCalculator<Square> {
        fn area(&self, _shape: &Square) -> f64 {
            1.0
        }
    }
}

pub mod lifetime_parameter {
    use cgp::prelude::*;

    use crate::components::Reader;

    pub struct Text;

    #[cgp_impl(new ReadText)]
    impl<'a> Reader<'a, Text> {
        fn read(&self, _source: &'a Text) -> &'a str {
            ""
        }
    }
}

pub mod through_facade {
    use cgp::prelude::*;

    #[cgp_impl(new GreetHello)]
    impl crate::facade::Welcomer {
        fn greet(&self) {}
    }
}

fn main() {}
