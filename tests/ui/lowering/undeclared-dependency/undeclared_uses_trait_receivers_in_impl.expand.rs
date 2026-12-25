#![feature(prelude_import)]
//! `#[cgp_impl]` bodies that call `get_count` on the context through different expressions.
//!
//! The tool reports `[CGP-E030]` only where it can read off the source that the receiver is the
//! context, as for a parenthesized `self`. It leaves rustc's `E0599`, which names the generated
//! `__Context__`, for a `let` annotated `&_`, a clone, a reborrow, and a closure's parameter,
//! although each one is the context.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
///The trait for the `get_count` operation.
pub trait GetCount {
    ///The `get_count` operation.
    fn get_count(&self) -> u64;
}
impl<__Context__> GetCount for __Context__
where
    Self: HasField<Symbol!("count"), Value = u64>,
{
    fn get_count(&self) -> u64 {
        let count: &u64 = HasField::get_field(
            self,
            ::core::marker::PhantomData::<Symbol!("count")>,
        );
        *count
    }
}
pub trait CanGreet {
    fn greet(&self) -> u64;
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) -> u64 {
        __Context__::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__) -> u64;
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> u64 {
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
    fn greet(__context__: &__Context__) -> u64 {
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
    fn greet(__context__: &__Context__) -> u64 {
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
impl<__Context__> Greeter<__Context__> for GreetInferred {
    fn greet(__context__: &__Context__) -> u64 {
        let context: &_ = __context__;
        context.get_count()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetInferred {}
///Provider `GreetInferred` for [`Greeter`].
pub struct GreetInferred;
impl<__Context__> Greeter<__Context__> for GreetCloned
where
    __Context__: Clone,
{
    fn greet(__context__: &__Context__) -> u64 {
        __context__.clone().get_count()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetCloned
where
    __Context__: Clone,
{}
///Provider `GreetCloned` for [`Greeter`].
pub struct GreetCloned;
impl<__Context__> Greeter<__Context__> for GreetParens {
    fn greet(__context__: &__Context__) -> u64 {
        (__context__).get_count()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetParens {}
///Provider `GreetParens` for [`Greeter`].
pub struct GreetParens;
impl<__Context__> Greeter<__Context__> for GreetReborrowed {
    fn greet(__context__: &__Context__) -> u64 {
        (&*__context__).get_count()
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetReborrowed {}
///Provider `GreetReborrowed` for [`Greeter`].
pub struct GreetReborrowed;
impl<__Context__> Greeter<__Context__> for GreetClosure {
    fn greet(__context__: &__Context__) -> u64 {
        let count = |context: &__Context__| context.get_count();
        count(__context__)
    }
}
impl<__Context__> IsProviderFor<GreeterComponent, __Context__, ()> for GreetClosure {}
///Provider `GreetClosure` for [`Greeter`].
pub struct GreetClosure;
fn main() {}
