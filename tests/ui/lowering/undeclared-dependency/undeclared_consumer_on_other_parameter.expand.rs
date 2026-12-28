#![feature(prelude_import)]
//! Bodies that call a component's method on another parameter than the context.
//!
//! `GreetGuest` and `welcome` call `guest.greet()`, and `Guest` lacks the bound `Guest: CanGreet`.
//! The parameter is one of the impl that the macro writes, so the tool leaves rustc's error, whose
//! last suggestion writes the bound. The tool drops the one before it, `Guest::greet()`, which
//! leaves the context out.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanGreet {
    fn greet(&self) -> u32;
}
impl<__Context__> CanGreet for __Context__
where
    __Context__: Greeter<__Context__>,
{
    fn greet(&self) -> u32 {
        <__Context__ as Greeter<__Context__>>::greet(self)
    }
}
///Provider trait for [`CanGreet`]. A provider imports this trait's component key, [`GreeterComponent`], beside it.
pub trait Greeter<__Context__>: IsProviderFor<GreeterComponent, __Context__, ()> {
    fn greet(__context__: &__Context__) -> u32;
}
impl<__Provider__, __Context__> Greeter<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<GreeterComponent>
        + IsProviderFor<GreeterComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<
        GreeterComponent,
    >>::Delegate: Greeter<__Context__>,
{
    fn greet(__context__: &__Context__) -> u32 {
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
    fn greet(__context__: &__Context__) -> u32 {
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
    fn greet(__context__: &__Context__) -> u32 {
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
pub trait CanHost<Guest> {
    fn host(&self, guest: &Guest) -> u32;
}
impl<__Context__, Guest> CanHost<Guest> for __Context__
where
    __Context__: Host<__Context__, Guest>,
{
    fn host(&self, guest: &Guest) -> u32 {
        <__Context__ as Host<__Context__, Guest>>::host(self, guest)
    }
}
///Provider trait for [`CanHost`]. A provider imports this trait's component key, [`HostComponent`], beside it.
pub trait Host<__Context__, Guest>: IsProviderFor<HostComponent, __Context__, (Guest)> {
    fn host(__context__: &__Context__, guest: &Guest) -> u32;
}
impl<__Provider__, __Context__, Guest> Host<__Context__, Guest> for __Provider__
where
    __Provider__: DelegateComponent<HostComponent>
        + IsProviderFor<HostComponent, __Context__, (Guest)>,
    <__Provider__ as DelegateComponent<
        HostComponent,
    >>::Delegate: Host<__Context__, Guest>,
{
    fn host(__context__: &__Context__, guest: &Guest) -> u32 {
        <<__Provider__ as DelegateComponent<
            HostComponent,
        >>::Delegate as Host<__Context__, Guest>>::host(__context__, guest)
    }
}
///Component marker for [`CanHost`].
pub struct HostComponent;
impl<__Context__, Guest> Host<__Context__, Guest> for UseContext
where
    __Context__: CanHost<Guest>,
{
    fn host(__context__: &__Context__, guest: &Guest) -> u32 {
        <__Context__ as CanHost<Guest>>::host(__context__, guest)
    }
}
impl<__Context__, Guest> IsProviderFor<HostComponent, __Context__, (Guest)>
for UseContext
where
    __Context__: CanHost<Guest>,
{}
impl<__Context__, Guest, __Components__, __Path__> Host<__Context__, Guest>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Guest)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Guest)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Guest)>>::Output,
    >>::Delegate: Host<__Context__, Guest>,
{
    fn host(__context__: &__Context__, guest: &Guest) -> u32 {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Guest)>>::Output,
        >>::Delegate as Host<__Context__, Guest>>::host(__context__, guest)
    }
}
impl<
    __Context__,
    Guest,
    __Components__,
    __Path__,
> IsProviderFor<HostComponent, __Context__, (Guest)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Guest)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Guest)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Guest)>>::Output,
    >>::Delegate: IsProviderFor<HostComponent, __Context__, (Guest)>
        + Host<__Context__, Guest>,
{}
impl<__Context__, Guest> Host<__Context__, Guest> for GreetGuest {
    fn host(__context__: &__Context__, guest: &Guest) -> u32 {
        guest.greet()
    }
}
impl<__Context__, Guest> IsProviderFor<HostComponent, __Context__, (Guest)>
for GreetGuest {}
///Provider `GreetGuest` for [`Host`].
pub struct GreetGuest;
///The trait for the `welcome` operation.
pub trait Welcome<Guest> {
    ///The `welcome` operation.
    fn welcome(&self, guest: &Guest) -> u32;
}
impl<__Context__, Guest> Welcome<Guest> for __Context__ {
    fn welcome(&self, guest: &Guest) -> u32 {
        guest.greet()
    }
}
fn main() {}
