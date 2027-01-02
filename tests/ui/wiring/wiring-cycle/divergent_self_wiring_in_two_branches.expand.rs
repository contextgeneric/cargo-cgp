#![feature(prelude_import)]
//! A lookup that grows in the type that the consumer trait is on, in two branches.
//!
//! `ShowWrapped` provides `CanShow` for a type by requiring it of both a `Vec` and an `Option` of
//! that type, so the requirements double at every step. The tool stops after a few steps, and names
//! `Vec<u32>` as the first larger type.
//!
//! CGP error class: wiring cycle (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/wiring-cycle.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanShow {
    fn show(&self) -> String;
}
impl<__Context__> CanShow for __Context__
where
    __Context__: Shower<__Context__>,
{
    fn show(&self) -> String {
        <__Context__ as Shower<__Context__>>::show(self)
    }
}
///Provider trait for [`CanShow`]. A provider imports this trait's component key, [`ShowerComponent`], beside it.
pub trait Shower<__Context__>: IsProviderFor<ShowerComponent, __Context__, ()> {
    fn show(__context__: &__Context__) -> String;
}
impl<__Provider__, __Context__> Shower<__Context__> for __Provider__
where
    __Provider__: DelegateComponent<ShowerComponent>
        + IsProviderFor<ShowerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<ShowerComponent>>::Delegate: Shower<__Context__>,
{
    fn show(__context__: &__Context__) -> String {
        <<__Provider__ as DelegateComponent<
            ShowerComponent,
        >>::Delegate as Shower<__Context__>>::show(__context__)
    }
}
///Component marker for [`CanShow`].
pub struct ShowerComponent;
impl<__Context__> Shower<__Context__> for UseContext
where
    __Context__: CanShow,
{
    fn show(__context__: &__Context__) -> String {
        <__Context__ as CanShow>::show(__context__)
    }
}
impl<__Context__> IsProviderFor<ShowerComponent, __Context__, ()> for UseContext
where
    __Context__: CanShow,
{}
impl<__Context__, __Components__, __Path__> Shower<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Shower<__Context__>,
{
    fn show(__context__: &__Context__) -> String {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Shower<__Context__>>::show(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<ShowerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<ShowerComponent, __Context__, ()> + Shower<__Context__>,
{}
impl<__Context__> Shower<__Context__> for ShowWrapped
where
    Vec<__Context__>: CanShow,
    Option<__Context__>: CanShow,
    __Context__: Sized,
{
    fn show(__context__: &__Context__) -> String {
        String::new()
    }
}
impl<__Context__> IsProviderFor<ShowerComponent, __Context__, ()> for ShowWrapped
where
    Vec<__Context__>: CanShow,
    Option<__Context__>: CanShow,
    __Context__: Sized,
{}
///Provider `ShowWrapped` for [`Shower`].
pub struct ShowWrapped;
impl DelegateComponent<ShowerComponent> for u32 {
    type Delegate = ShowWrapped;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for u32
where
    ShowWrapped: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
impl<T> DelegateComponent<ShowerComponent> for Vec<T> {
    type Delegate = ShowWrapped;
}
impl<
    T,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for Vec<T>
where
    ShowWrapped: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
impl<T> DelegateComponent<ShowerComponent> for Option<T> {
    type Delegate = ShowWrapped;
}
impl<
    T,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<ShowerComponent, __Context__, __Params__> for Option<T>
where
    ShowWrapped: IsProviderFor<ShowerComponent, __Context__, __Params__>,
{}
trait __Checku32<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __Checku32<ShowerComponent, ()> for u32 {}
fn main() {}
