#![feature(prelude_import)]
//! Entries that a macro of the program writes in two modules, with a value that one of them has.
//!
//! The entries share the place in the macro's body. In `shop`, `GreetAround` is imported, and it
//! leads back to itself, so the call on `Shop` is a cycle. In `mall`, the name does not resolve, so
//! the call on `Mall` overflows (`E0275`) only for that. The tool takes the error on the name for
//! the first entry's. It drops the cycle of `Shop`, and keeps the overflow of `Mall`.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self);
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) {
        __Context__::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__);
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) {
        <__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) {
        __Context__::greet(__context__)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
where
    __Context__: CanGreet,
{}
impl<__Context__, __Components__, __Path__> Greeter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) {
        <__Components__ as DelegateComponent<__Path__>>::Delegate::greet(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<GreeterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
        + Greeter<__Context__>,
{}
pub mod parts {
    use cgp::prelude::*;
    use crate::{CanGreet, Greeter, GreeterComponent};
    impl<__Context__> Greeter<__Context__> for GreetAround
    where
        __Context__: CanGreet,
    {
        fn greet(__context__: &__Context__) {
            CanGreet::greet(__context__);
        }
    }
    impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetAround
    where
        __Context__: CanGreet,
    {}
    ///Provider `GreetAround` for [`Greeter`].
    pub struct GreetAround;
}
macro_rules! wire_value {
    ($context:ident) => {
        delegate_components! { $context { GreeterComponent : GreetAround, } }
    };
}
pub mod shop {
    use cgp::prelude::*;
    use crate::GreeterComponent;
    use crate::parts::GreetAround;
    pub struct Shop;
    impl DelegateComponent<GreeterComponent> for Shop {
        type Delegate = GreetAround;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<GreeterComponent, __Context__, __Params__> for Shop
    where
        GreetAround: IsProviderFor<GreeterComponent, __Context__, __Params__>,
    {}
}
pub mod mall {
    use cgp::prelude::*;
    use crate::GreeterComponent;
    pub struct Mall;
    impl DelegateComponent<GreeterComponent> for Mall {
        type Delegate = GreetAround;
    }
    impl<
        __Context__,
        __Params__: ?Sized,
    > IsProviderFor<GreeterComponent, __Context__, __Params__> for Mall
    where
        GreetAround: IsProviderFor<GreeterComponent, __Context__, __Params__>,
    {}
}
fn main() {
    shop::Shop.greet();
    mall::Mall.greet();
}
