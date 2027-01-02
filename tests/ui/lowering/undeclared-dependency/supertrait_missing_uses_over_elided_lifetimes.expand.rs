#![feature(prelude_import)]
//! Requirements over every lifetime, in methods that need them for a lifetime without a name.
//!
//! rustc writes the bound for such a lifetime as `TagFor<&str>` or `CanBorrow<'_>`. The
//! declarations `for<'b> TagFor<&'b str>` and `for<'b> CanBorrow<'b>` hold for it too, so one
//! `[CGP-E036]` for each provider stands for all of its errors.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait TagFor<T: ?Sized> {}
pub trait CanBorrow<'a> {}
pub struct Tagged<'a, T: TagFor<&'a str>>(pub &'a str, pub T);
pub struct Borrowed<'a, T: CanBorrow<'a>>(pub &'a str, pub T);
pub trait CanGreet: for<'b> TagFor<&'b str> + for<'b> CanBorrow<'b> {
    fn greet(&self, name: &str);
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: for<'b> TagFor<&'b str> + for<'b> CanBorrow<'b>,
    __Context__: Greeter<__Context__>,
{
    fn greet(&self, name: &str) {
        <__Context__ as Greeter<__Context__>>::greet(self, name)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()>
where
    __Context__: for<'b> TagFor<&'b str> + for<'b> CanBorrow<'b>,
{
    fn greet(__context__: &__Context__, name: &str);
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Context__: for<'b> TagFor<&'b str> + for<'b> CanBorrow<'b>,
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__, name: &str) {
        <<__Provider__ as DelegateComponent<
            GreeterComponent,
        >>::Delegate as Greeter<__Context__>>::greet(__context__, name)
    }
}
///Component marker for [`CanGreet`].
pub struct GreeterComponent;
impl<__Context__> Greeter<__Context__> for UseContext
where
    __Context__: for<'b> TagFor<&'b str> + for<'b> CanBorrow<'b>,
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__, name: &str) {
        <__Context__ as CanGreet>::greet(__context__, name)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
where
    __Context__: for<'b> TagFor<&'b str> + for<'b> CanBorrow<'b>,
    __Context__: CanGreet,
{}
impl<__Context__, __Components__, __Path__> Greeter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: for<'b> TagFor<&'b str> + for<'b> CanBorrow<'b>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__, name: &str) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Greeter<__Context__>>::greet(__context__, name)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<GreeterComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: for<'b> TagFor<&'b str> + for<'b> CanBorrow<'b>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
        + Greeter<__Context__>,
{}
impl<__Context__> Greeter<__Context__> for GreetTagged {
    fn greet(__context__: &__Context__, _name: &str) {
        let _tagged: Option<Tagged<'_, __Context__>> = None;
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetTagged {}
///Provider `GreetTagged` for [`Greeter`].
pub struct GreetTagged;
impl<__Context__> Greeter<__Context__> for GreetBorrowed {
    fn greet(__context__: &__Context__, _name: &str) {
        let _borrowed: Option<Borrowed<'_, __Context__>> = None;
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetBorrowed {}
///Provider `GreetBorrowed` for [`Greeter`].
pub struct GreetBorrowed;
impl<__Context__> Greeter<__Context__> for GreetByCall {
    fn greet(__context__: &__Context__, name: &str) {
        fn tag<'a, T: TagFor<&'a str>>(_context: &T, _name: &'a str) {}
        tag(__context__, name)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetByCall {}
///Provider `GreetByCall` for [`Greeter`].
pub struct GreetByCall;
fn main() {}
