#![feature(prelude_import)]
//! A requirement over every lifetime whose argument is a function type with a `for<'a>` of its own.
//!
//! `#[uses(for<'b> TagFor<for<'a> fn(&'b u8, &'a u8)>)]` declares the trait for a `'b` that is
//! `'static`, as `GreetFixed` needs it. No `'b` gives `for<'a> fn(&'a u8, &'a u8)`, since the
//! function type alone knows its `'a`. rustc's error on that bound stays, for `GreetSame` beside
//! the `[CGP-E036]` and for `GreetDeclared` alone.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait TagFor<T> {}
pub struct Fixed<T: TagFor<for<'a> fn(&'static u8, &'a u8)>>(pub T);
pub struct Same<T: TagFor<for<'a> fn(&'a u8, &'a u8)>>(pub T);
pub trait CanGreet: for<'b> TagFor<for<'a> fn(&'b u8, &'a u8)> {
    type Output;
    fn greet(&self);
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: for<'b> TagFor<for<'a> fn(&'b u8, &'a u8)>,
    __Context__: Greeter<__Context__>,
{
    type Output = <__Context__ as Greeter<__Context__>>::Output;
    fn greet(&self) {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()>
where
    __Context__: for<'b> TagFor<for<'a> fn(&'b u8, &'a u8)>,
{
    type Output;
    fn greet(__context__: &__Context__);
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Context__: for<'b> TagFor<for<'a> fn(&'b u8, &'a u8)>,
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    type Output = <<__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate as Greeter<__Context__>>::Output;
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
    __Context__: for<'b> TagFor<for<'a> fn(&'b u8, &'a u8)>,
    __Context__: CanGreet,
{
    type Output = <__Context__ as CanGreet>::Output;
    fn greet(__context__: &__Context__) {
        <__Context__ as CanGreet>::greet(__context__)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
where
    __Context__: for<'b> TagFor<for<'a> fn(&'b u8, &'a u8)>,
    __Context__: CanGreet,
{}
impl<__Context__, __Components__, __Path__> Greeter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: for<'b> TagFor<for<'a> fn(&'b u8, &'a u8)>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<__Context__>,
{
    type Output = <<__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate as Greeter<__Context__>>::Output;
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
    __Context__: for<'b> TagFor<for<'a> fn(&'b u8, &'a u8)>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
        + Greeter<__Context__>,
{}
impl<__Context__> Greeter<__Context__> for GreetFixed {
    type Output = Option<Fixed<__Context__>>;
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetFixed {}
///Provider `GreetFixed` for [`Greeter`].
pub struct GreetFixed;
impl<__Context__> Greeter<__Context__> for GreetSame {
    type Output = Option<Same<__Context__>>;
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetSame {}
///Provider `GreetSame` for [`Greeter`].
pub struct GreetSame;
impl<__Context__> Greeter<__Context__> for GreetDeclared
where
    __Context__: for<'b> TagFor<for<'a> fn(&'b u8, &'a u8)>,
{
    type Output = Option<Same<__Context__>>;
    fn greet(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetDeclared
where
    __Context__: for<'b> TagFor<for<'a> fn(&'b u8, &'a u8)>,
{}
///Provider `GreetDeclared` for [`Greeter`].
pub struct GreetDeclared;
fn main() {}
