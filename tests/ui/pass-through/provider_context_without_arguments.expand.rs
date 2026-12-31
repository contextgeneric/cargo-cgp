#![feature(prelude_import)]
//! A `#[cgp_impl]` names a concrete context without its generic argument, and two of its methods
//! take `&self`. Each `E0107` must be on the name in the header of the `impl`, which rustc reports
//! for both impls that the macro writes. The macro also writes the type of the context for each
//! receiver, and those copies must not report the error at the `&self`.
//!
//! CGP error class: none; plain Rust the tool passes through.
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub struct Holder<T>(pub T);
pub trait CanGreet {
    fn greet(&self) -> u8;
    fn greet_again(&self) -> u8;
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) -> u8 {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
    fn greet_again(&self) -> u8 {
        <__Context__ as Greeter<__Context__>>::greet_again(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__) -> u8;
    fn greet_again(__context__: &__Context__) -> u8;
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> u8 {
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
    fn greet_again(__context__: &__Context__) -> u8 {
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<__Context__>>::greet_again(__context__)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) -> u8 {
        <__Context__ as CanGreet>::greet(__context__)
    }
    fn greet_again(__context__: &__Context__) -> u8 {
        <__Context__ as CanGreet>::greet_again(__context__)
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
    fn greet(__context__: &__Context__) -> u8 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Greeter<__Context__>>::greet(__context__)
    }
    fn greet_again(__context__: &__Context__) -> u8 {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Greeter<__Context__>>::greet_again(__context__)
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
impl Greeter<Holder> for GreetHolder {
    fn greet(__context__: &Holder) -> u8 {
        1
    }
    fn greet_again(__context__: &Holder) -> u8 {
        2
    }
}
impl IsProviderFor<GreeterComponent, Holder, ()> for GreetHolder {}
///Provider `GreetHolder` for [`Greeter`].
pub struct GreetHolder;
fn main() {}
