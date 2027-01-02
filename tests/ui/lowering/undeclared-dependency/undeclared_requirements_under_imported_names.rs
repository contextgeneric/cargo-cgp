//! Providers without the requirements of their component, in modules that import the traits under
//! other names than their declarations'.
//!
//! `GreetNothing` declares neither requirement, and `TakeNothing` writes a bare `Item` that
//! `HasItemType` declares. The messages write each trait, the first provider trait included, by the
//! name that the module has, so `#[uses(Tagged<u8>)]` and `#[use_type(Items.Item)]` compile there.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).

//@quality: acceptable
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
