#![feature(prelude_import)]
//! Definitions inside the body of a provider's method. The provider and the one inside it lack the
//! `HasAge` of their component, and a `#[cgp_fn]` inside needs `HasAge` for a type that it writes.
//!
//! Each provider gets a `[CGP-E036]` of its own, which explains the errors in its own body alone.
//! The function's `E0277` stays as rustc wrote it, on the generated `__Context__`.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait HasAge {
    fn age(&self) -> &u8;
}
impl<__Context__> HasAge for __Context__
where
    __Context__: HasField<Symbol!("age"), Value = u8>,
{
    fn age(&self) -> &u8 {
        HasField::get_field(self, ::core::marker::PhantomData::<Symbol!("age")>)
    }
}
pub struct Aged<T: HasAge>(pub T);
pub trait CanGreet: HasAge {
    fn greet(&self);
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: HasAge,
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()>
where
    __Context__: HasAge,
{
    fn greet(__context__: &__Context__);
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Context__: HasAge,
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
    __Context__: HasAge,
    __Context__: CanGreet,
{
    fn greet(__context__: &__Context__) {
        <__Context__ as CanGreet>::greet(__context__)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for UseContext
where
    __Context__: HasAge,
    __Context__: CanGreet,
{}
impl<__Context__, __Components__, __Path__> Greeter<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: HasAge,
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
    __Context__: HasAge,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<GreeterComponent, __Context__, ()>
        + Greeter<__Context__>,
{}
impl<__Context__> Greeter<__Context__> for GreetOuter {
    fn greet(__context__: &__Context__) {
        impl<__Context__> Greeter<__Context__> for GreetInner {
            fn greet(__context__: &__Context__) {
                let _in_inner: Option<Aged<__Context__>> = None;
            }
        }
        impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()>
        for GreetInner {}
        ///Provider `GreetInner` for [`Greeter`].
        pub struct GreetInner;
        ///The trait for the `helper` operation.
        trait Helper {
            ///The `helper` operation.
            fn helper(&self) -> bool;
        }
        impl<__Context__> Helper for __Context__ {
            fn helper(&self) -> bool {
                let in_function: Option<Aged<Self>> = None;
                in_function.is_none()
            }
        }
        let _in_outer: Option<Aged<__Context__>> = None;
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetOuter {}
///Provider `GreetOuter` for [`Greeter`].
pub struct GreetOuter;
fn main() {}
