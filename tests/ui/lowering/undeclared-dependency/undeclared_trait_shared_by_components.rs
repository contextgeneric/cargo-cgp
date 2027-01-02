//! Calls of `describe` where two components declare it.
//!
//! Each module has one of the two traits in scope, and the tool names that one, for a method call
//! and for `Self::describe(self)`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
//@codes: CGP-E030

pub mod zebra {
    use cgp::prelude::*;

    #[cgp_component(ZebraDescriber)]
    pub trait CanDescribeZebra {
        fn describe(&self) -> String;
    }
}

pub mod apple {
    use cgp::prelude::*;

    #[cgp_component(AppleDescriber)]
    pub trait CanDescribeApple {
        fn describe(&self) -> String;
    }
}

pub mod uses_zebra {
    use cgp::prelude::*;

    use super::zebra::CanDescribeZebra;

    #[cgp_fn]
    pub fn greet(&self) -> String {
        self.describe()
    }
}

pub mod uses_apple {
    use cgp::prelude::*;

    use super::apple::CanDescribeApple;

    #[cgp_fn]
    pub fn greet(&self) -> String {
        self.describe()
    }
}

pub mod uses_apple_by_path {
    use cgp::prelude::*;

    use super::apple::CanDescribeApple;

    #[cgp_fn]
    pub fn greet(&self) -> String {
        Self::describe(self)
    }
}

fn main() {}
