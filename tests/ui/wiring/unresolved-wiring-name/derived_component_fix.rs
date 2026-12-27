//! The attribute that `[CGP-E070]` gives for a provider header whose derived component name is not
//! its component's.
//!
//! The macro derives the component from the trait name the header writes, so a trait imported under
//! another name, `impl G`, names no component, and the `help` binds the real one explicitly. It
//! writes the header's attribute with the component: `: Key` after the provider of
//! `#[cgp_impl(...)]`, and `(Key)` after `#[cgp_provider]`. A key that the module does not import
//! goes by its path, as in `renamed_without_key`. A key's parameters take the header's arguments.
//! Where the header writes none, as `impl AreaCalculator` for `AreaCalculatorComponent<Shape>`, the
//! parameter's name stands in for the argument. The `help` is text alone, so no editor applies it.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).

//@quality: acceptable
//@codes: CGP-E070
//@json

pub mod components {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_component {
        name: AreaCalculatorComponent<Shape>,
        provider: AreaCalculator,
    }]
    pub trait CanCalculateArea<Shape> {
        fn area(&self, shape: &Shape) -> f64;
    }
}

pub mod renamed_without_key {
    use cgp::prelude::*;

    use crate::components::Greeter as G;

    #[cgp_impl(new GreetHello)]
    impl G {
        fn greet(&self) -> String {
            "Hello".to_owned()
        }
    }
}

pub mod renamed_raw_provider {
    use cgp::prelude::*;

    use crate::components::{Greeter as G, GreeterComponent};

    pub struct GreetRaw;

    #[cgp_provider]
    impl<Context> G<Context> for GreetRaw {
        fn greet(_context: &Context) -> String {
            "Hi".to_owned()
        }
    }
}

pub mod parameterized {
    use cgp::prelude::*;

    use crate::components::{AreaCalculator, AreaCalculatorComponent};

    pub struct Square(pub f64);

    #[cgp_impl(new SquareArea)]
    impl AreaCalculator<Square> {
        fn area(&self, shape: &Square) -> f64 {
            shape.0 * shape.0
        }
    }

    #[cgp_impl(new AnyArea)]
    impl AreaCalculator {
        fn area(&self, _shape: &u32) -> f64 {
            1.0
        }
    }
}

fn main() {}
