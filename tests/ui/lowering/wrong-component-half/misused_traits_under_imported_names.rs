//! The wrong half of a component in `#[uses]`, in a `#[cgp_impl]` header, and in `#[use_provider]`,
//! in modules that import both traits under other names.
//!
//! The caret of each error is on the module's name, such as `GreetProvider`. The message and its
//! `help` use the declared names, `Greeter` and `CanGreet`, which these modules do not have, so the
//! code that the `help` writes does not compile. In `by_path`, the module has no name for either
//! trait.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E032 CGP-E034 CGP-E037

pub mod traits {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> bool;
    }

    #[cgp_component(Shower)]
    pub trait CanShow<Value> {
        fn show(&self, value: Value) -> bool;
    }
}

pub mod in_uses {
    use cgp::prelude::*;

    use super::traits::{CanGreet as Greets, Greeter as GreetProvider};

    #[cgp_fn]
    #[uses(GreetProvider)]
    pub fn greet_twice(&self) -> bool {
        self.greet() && self.greet()
    }
}

pub mod in_header {
    use cgp::prelude::*;

    use super::traits::{CanShow as Shows, Shower as ShowProvider};

    #[cgp_impl(new ShowNothing)]
    impl Shows<u8> {
        fn show(&self, _value: u8) -> bool {
            false
        }
    }
}

pub mod in_bound {
    use cgp::prelude::*;

    use super::names::*;

    #[cgp_impl(new GreetTwice<Inner>)]
    #[use_provider(Inner: Greets)]
    impl<Inner> GreetProvider {
        fn greet(&self) -> bool {
            Inner::greet(self) && Inner::greet(self)
        }
    }
}

pub mod names {
    pub use super::traits::{
        CanGreet as Greets, Greeter as GreetProvider, GreeterComponent as GreetProviderComponent,
    };
}

pub mod by_path {
    use cgp::prelude::*;

    #[cgp_impl(new GreetNever)]
    impl super::traits::CanGreet {
        fn greet(&self) -> bool {
            false
        }
    }
}

fn main() {}
