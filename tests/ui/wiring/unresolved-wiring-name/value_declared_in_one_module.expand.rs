#![feature(prelude_import)]
//! Entries that a macro of the program writes in two modules, with a value that one of them has.
//!
//! The entries share the place in the macro's body. In `mall`, `GreetAround` is not imported, so
//! rustc's `E0425` stays with its import, and the overflow (`E0275`) of the call on `Mall` is
//! dropped as its consequence. In `shop`, the name resolves to a provider that leads back to
//! itself. The error on the name does not explain that cycle, so the tool keeps its `[CGP-E020]`.
//!
//! CGP error class: unresolved wiring name (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/unresolved-wiring-name.md).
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
        <__Context__ as Greeter<__Context__>>::greet(self)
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
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) {
        <__Context__ as CanGreet>::greet(__context__)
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
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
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
