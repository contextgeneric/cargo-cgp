//! Calls of `describe` where two components declare it.
//!
//! A note of rustc's error points at the trait in scope, so `uses_zebra` and `uses_apple` each get
//! the right one. In the form `Self::describe(self)`, no note does, and the tool names the first
//! trait in the compiler's order, `CanDescribeZebra`, although only `CanDescribeApple` is in scope.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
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
