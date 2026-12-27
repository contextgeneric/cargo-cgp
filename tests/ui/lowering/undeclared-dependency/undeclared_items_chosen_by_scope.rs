//! Undeclared items whose function several traits declare, of which the module has one in scope.
//!
//! The tool names the trait in scope, which is the one that the program means. An import without a
//! name, `as _`, and one inside the function bring a trait into scope as well, although the
//! attribute then needs an import of its own, so no help writes it. In `out_of_scope`, the module
//! has neither trait. The tool then names the first consumer trait, and nothing says that the other
//! one fits too.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E030 CGP-E031

pub mod first {
    use cgp::prelude::*;

    #[cgp_component(FirstDescriber)]
    pub trait CanDescribeFirst {
        fn describe(&self) -> String;
    }
}

pub mod second {
    use cgp::prelude::*;

    #[cgp_component(SecondDescriber)]
    pub trait CanDescribeSecond {
        fn describe(&self) -> String;
    }
}

pub mod without_a_name {
    use cgp::prelude::*;

    use super::second::CanDescribeSecond as _;

    #[cgp_fn]
    pub fn greet(&self) -> String {
        Self::describe(self)
    }
}

pub mod in_the_function {
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn greet(&self) -> String {
        use super::second::CanDescribeSecond;

        Self::describe(self)
    }
}

pub mod passed_on {
    use cgp::prelude::*;

    use super::second::CanDescribeSecond;

    #[cgp_fn]
    pub fn greet(&self) -> String {
        Some(self).map(Self::describe).unwrap()
    }
}

pub mod out_of_scope {
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn greet(&self) -> String {
        Self::describe(self)
    }
}

pub mod provider {
    use cgp::prelude::*;

    use super::second::SecondDescriber;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetWith<Inner>)]
    impl<Inner> Greeter {
        fn greet(&self) -> String {
            Inner::describe(self)
        }
    }
}

fn main() {}
