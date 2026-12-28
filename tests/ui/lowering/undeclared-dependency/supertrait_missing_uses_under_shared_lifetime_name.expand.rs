#![feature(prelude_import)]
//! A provider whose own lifetime has the name of the one in the requirement's `for<'b>`.
//!
//! The component requires `for<'b> TagFor<(&'b u8, &'a u8)>`, and the provider calls the
//! component's `'a` by the name `'b`. The `[CGP-E036]` writes both lifetimes as `'b`. A declaration
//! in that form does not compile, so the tool gives no help. A right one gives the binder another
//! name, `#[uses(for<'c> TagFor<(&'c u8, &'b u8)>)]`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait TagFor<T> {}
pub trait CanGreet<'a>: for<'b> TagFor<(&'b u8, &'a u8)> {
    fn greet(&self, count: &'a u8);
}
impl<'a, __Context__> CanGreet<'a> for __Context__
where
    __Context__: for<'b> TagFor<(&'b u8, &'a u8)>,
    __Context__: Greeter<'a, __Context__>,
{
    fn greet(&self, count: &'a u8) {
        <__Context__ as Greeter<'a, __Context__>>::greet(self, count)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<
    'a,
    __Context__,
>: IsProviderFor<GreeterComponent, __Context__, (Life<'a>)>
where
    __Context__: for<'b> TagFor<(&'b u8, &'a u8)>,
{
    fn greet(__context__: &__Context__, count: &'a u8);
}
impl<'a, __Provider__, __Context__> Greeter<'a, __Context__> for __Provider__
where
    __Context__: for<'b> TagFor<(&'b u8, &'a u8)>,
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, (Life<'a>)>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<'a, __Context__>,
{
    fn greet(__context__: &__Context__, count: &'a u8) {
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<'a, __Context__>>::greet(__context__, count)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<'a, __Context__> Greeter<'a, __Context__> for UseContext
where
    __Context__: for<'b> TagFor<(&'b u8, &'a u8)>,
    __Context__: CanGreet<'a>,
{
    fn greet(__context__: &__Context__, count: &'a u8) {
        <__Context__ as CanGreet<'a>>::greet(__context__, count)
    }
}
impl<'a, __Context__> IsProviderFor<GreeterComponent, __Context__, (Life<'a>)>
for UseContext
where
    __Context__: for<'b> TagFor<(&'b u8, &'a u8)>,
    __Context__: CanGreet<'a>,
{}
impl<'a, __Context__, __Components__, __Path__> Greeter<'a, __Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: for<'b> TagFor<(&'b u8, &'a u8)>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<'a, __Context__>,
{
    fn greet(__context__: &__Context__, count: &'a u8) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Greeter<'a, __Context__>>::greet(__context__, count)
    }
}
impl<
    'a,
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<GreeterComponent, __Context__, (Life<'a>)>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: for<'b> TagFor<(&'b u8, &'a u8)>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<'a, __Context__>,
{}
impl<'b, __Context__> Greeter<'b, __Context__> for GreetHello {
    fn greet(__context__: &__Context__, _count: &'b u8) {}
}
impl<'b, __Context__> IsProviderFor<GreeterComponent, __Context__, (Life<'b>)>
for GreetHello {}
///Provider `GreetHello` for [`Greeter`].
pub struct GreetHello;
fn main() {}
