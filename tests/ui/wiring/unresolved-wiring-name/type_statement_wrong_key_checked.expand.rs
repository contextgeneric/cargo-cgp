#![feature(prelude_import)]
//! A wrong key in a `type` statement of `delegate_and_check_components!`, which checks it as well.
//!
//! The check of `OtherType`, of `OtherComponent`, and of `WithParams` fails on the key that the
//! statement names wrongly, so it says nothing new. `Apart` has a table of its own for the check,
//! whose error stays. `cgp_namespace!` takes the same statement, and checks nothing.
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
pub struct Label;
pub struct OtherType;
impl DelegateComponent<Label> for OtherType
where
    TypeKey<Label>: ::core::marker::Sized,
{
    type Delegate = UseType<String>;
}
impl<__Context__, __Params__: ?Sized> IsProviderFor<Label, __Context__, __Params__>
for OtherType
where
    UseType<String>: IsProviderFor<Label, __Context__, __Params__>,
{}
trait __CanUseOtherType<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CanUseOtherType<Label, ()> for OtherType {}
pub struct OtherComponent;
impl DelegateComponent<GreeterComponent> for OtherComponent
where
    TypeKey<GreeterComponent>: ::core::marker::Sized,
{
    type Delegate = UseType<String>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for OtherComponent
where
    UseType<String>: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
trait __CanUseOtherComponent<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CanUseOtherComponent<GreeterComponent, ()> for OtherComponent {}
pub struct WithParams;
impl DelegateComponent<Label> for WithParams
where
    TypeKey<Label>: ::core::marker::Sized,
{
    type Delegate = UseType<String>;
}
impl<__Context__, __Params__: ?Sized> IsProviderFor<Label, __Context__, __Params__>
for WithParams
where
    UseType<String>: IsProviderFor<Label, __Context__, __Params__>,
{}
trait __CanUseWithParams<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CanUseWithParams<Label, u8> for WithParams {}
impl __CanUseWithParams<Label, u16> for WithParams {}
pub struct Apart;
impl DelegateComponent<GreeterComponent> for Apart
where
    TypeKey<GreeterComponent>: ::core::marker::Sized,
{
    type Delegate = UseType<String>;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<GreeterComponent, __Context__, __Params__> for Apart
where
    UseType<String>: IsProviderFor<GreeterComponent, __Context__, __Params__>,
{}
trait __CheckApart<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CheckApart<GreeterComponent, ()> for Apart {}
///Wiring table for the `Names` namespace.
pub struct __NamesComponents;
///The `Names` namespace's wiring table.
pub trait Names<__Table__> {
    ///The provider table the `Names` namespace delegates to.
    type Delegate;
}
impl<__Table__> Names<__Table__> for Label
where
    TypeKey<Label>: ::core::marker::Sized,
{
    type Delegate = UseType<String>;
}
fn main() {}
