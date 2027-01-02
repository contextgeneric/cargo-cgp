#![feature(prelude_import)]
//! `#[cgp_impl]` headers that name the consumer trait, beside checks that fail with the right
//! header too.
//!
//! Each header is `[CGP-E032]`. The impl for `GreetWith<u8>` does not serve `GreetWith<u16>`, and
//! `casual::GreetPair` only shares its name with the provider of the module `polite`. Both checks
//! therefore keep a report of their own.
//!
//! CGP error class: wrong component half (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/wrong-component-half.md).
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
pub struct GreetWith<T>(pub T);
impl<__Context__> CanGreet<__Context__> for GreetWith<u8> {
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<CanGreetComponent, __Context__, ()> for GreetWith<u8> {}
pub mod polite {
    use super::*;
    impl<__Context__, T> CanGreet<__Context__> for GreetPair<T> {
        fn greet(__context__: &__Context__) {}
    }
    impl<__Context__, T> IsProviderFor<CanGreetComponent, __Context__, ()>
    for GreetPair<T> {}
    ///Provider `GreetPair` for [`CanGreet`].
    pub struct GreetPair<T>(pub ::core::marker::PhantomData<T>);
}
pub mod casual {
    pub struct GreetPair<T>(pub T);
}
pub struct App;
impl DelegateComponent<GreeterComponent> for App {
    type Delegate = GreetWith<u16>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for App
where
    GreetWith<u16>: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
trait __CheckApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApp<GreeterComponent, ()> for App {}
pub struct Robot;
impl DelegateComponent<GreeterComponent> for Robot {
    type Delegate = casual::GreetPair<u8>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Robot
where
    casual::GreetPair<u8>: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
trait __CheckRobot<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckRobot<GreeterComponent, ()> for Robot {}
fn main() {}
