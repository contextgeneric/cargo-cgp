//! Providers without the requirements of their component, in modules that import the traits under
//! other names than their declarations'.
//!
//! `GreetNothing` declares neither requirement, and `TakeNothing` writes a bare `Item` that
//! `HasItemType` declares. The first provider trait has another name as well. The help has to write
//! the names that the module has, since `HasTag` and `HasItemType` are not in scope.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md

//@quality: usability
//@codes: CGP-E035 CGP-E036

pub mod traits {
    use cgp::prelude::*;

    #[cgp_component(TagGetter)]
    pub trait HasTag<Tag> {
        fn tag(&self) -> Tag;
    }

    #[cgp_type]
    pub trait HasItemType {
        type Item;
    }

    #[cgp_component(Greeter)]
    #[extend(HasTag<u8>, HasItemType)]
    pub trait CanGreet {
        fn greet(&self) -> bool;
    }

    #[cgp_component(Taker)]
    #[use_type(HasItemType.Item)]
    pub trait CanTake {
        fn take(&self, item: &Item) -> bool;
    }
}

pub mod requirements {
    use cgp::prelude::*;

    #[allow(unused_imports)]
    use super::traits::{
        Greeter as GreetProvider, GreeterComponent as GreetProviderComponent, HasItemType as Items,
        HasTag as Tagged,
    };

    #[cgp_impl(new GreetNothing)]
    impl GreetProvider {
        fn greet(&self) -> bool {
            true
        }
    }
}

pub mod bare_type {
    use cgp::prelude::*;

    #[allow(unused_imports)]
    use super::traits::{HasItemType as Items, Taker, TakerComponent};

    #[cgp_impl(new TakeNothing)]
    impl Taker {
        fn take(&self, _item: &Item) -> bool {
            true
        }
    }
}

fn main() {}
