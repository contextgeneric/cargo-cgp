#![feature(prelude_import)]
//! Two entries of a `delegate_and_check_components!` table whose keys overlap.
//!
//! The table of `App` wires `KeyedComponent<I>` for every `I`, and then `KeyedComponent<u8>`. The
//! one of `Shop` wires them the other way round. The two wirings conflict, which is the
//! `[CGP-E010]` on each table. The checks of the two entries conflict as well, and say nothing new,
//! so the tool drops their errors.
//!
//! CGP error class: conflicting wiring (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/wiring/conflicting-wiring.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait CanKey<I> {
    fn key(&self, value: I);
}
impl<__Context__, I> CanKey<I> for __Context__
where
    __Context__: Keyed<__Context__, I>,
{
    fn key(&self, value: I) {
        <__Context__ as Keyed<__Context__, I>>::key(self, value)
    }
}
///Provider trait for [`CanKey`]. A provider imports this trait's component key, [`KeyedComponent`], beside it.
pub trait Keyed<__Context__, I>: IsProviderFor<KeyedComponent<I>, __Context__, (I)> {
    fn key(__context__: &__Context__, value: I);
}
impl<__Provider__, __Context__, I> Keyed<__Context__, I> for __Provider__
where
    __Provider__: DelegateComponent<KeyedComponent<I>>
        + IsProviderFor<KeyedComponent<I>, __Context__, (I)>,
    <__Provider__ as DelegateComponent<
        KeyedComponent<I>,
    >>::Delegate: Keyed<__Context__, I>,
{
    fn key(__context__: &__Context__, value: I) {
        <<__Provider__ as DelegateComponent<
            KeyedComponent<I>,
        >>::Delegate as Keyed<__Context__, I>>::key(__context__, value)
    }
}
///Component marker for [`CanKey`].
pub struct KeyedComponent<I>(pub ::core::marker::PhantomData<I>);
impl<__Context__, I> Keyed<__Context__, I> for UseContext
where
    __Context__: CanKey<I>,
{
    fn key(__context__: &__Context__, value: I) {
        <__Context__ as CanKey<I>>::key(__context__, value)
    }
}
impl<__Context__, I> IsProviderFor<KeyedComponent<I>, __Context__, (I)> for UseContext
where
    __Context__: CanKey<I>,
{}
impl<__Context__, I, __Components__, __Path__> Keyed<__Context__, I>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@I)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@I)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@I)>>::Output,
    >>::Delegate: Keyed<__Context__, I>,
{
    fn key(__context__: &__Context__, value: I) {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@I)>>::Output,
        >>::Delegate as Keyed<__Context__, I>>::key(__context__, value)
    }
}
impl<
    __Context__,
    I,
    __Components__,
    __Path__,
> IsProviderFor<KeyedComponent<I>, __Context__, (I)>
for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@I)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@I)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@I)>>::Output,
    >>::Delegate: IsProviderFor<KeyedComponent<I>, __Context__, (I)>
        + Keyed<__Context__, I>,
{}
impl<__Context__, I> Keyed<__Context__, I> for KeyAny {
    fn key(__context__: &__Context__, _value: I) {}
}
impl<__Context__, I> IsProviderFor<KeyedComponent<I>, __Context__, (I)> for KeyAny {}
///Provider `KeyAny` for [`Keyed`].
pub struct KeyAny;
pub struct App;
impl<I> DelegateComponent<KeyedComponent<I>> for App {
    type Delegate = KeyAny;
}
impl<
    I,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<KeyedComponent<I>, __Context__, __Params__> for App
where
    KeyAny: IsProviderFor<KeyedComponent<I>, __Context__, __Params__>,
{}
impl DelegateComponent<KeyedComponent<u8>> for App {
    type Delegate = KeyAny;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<KeyedComponent<u8>, __Context__, __Params__> for App
where
    KeyAny: IsProviderFor<KeyedComponent<u8>, __Context__, __Params__>,
{}
trait __CanUseApp<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl<I> __CanUseApp<KeyedComponent<I>, u8> for App {}
impl __CanUseApp<KeyedComponent<u8>, u8> for App {}
pub struct Shop;
impl DelegateComponent<KeyedComponent<u8>> for Shop {
    type Delegate = KeyAny;
}
impl<
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<KeyedComponent<u8>, __Context__, __Params__> for Shop
where
    KeyAny: IsProviderFor<KeyedComponent<u8>, __Context__, __Params__>,
{}
impl<I> DelegateComponent<KeyedComponent<I>> for Shop {
    type Delegate = KeyAny;
}
impl<
    I,
    __Context__,
    __Params__: ?Sized,
> IsProviderFor<KeyedComponent<I>, __Context__, __Params__> for Shop
where
    KeyAny: IsProviderFor<KeyedComponent<I>, __Context__, __Params__>,
{}
trait __CanUseShop<
    __Component__,
    __Params__: ?Sized,
>: CanUseComponent<__Component__, __Params__> {}
impl __CanUseShop<KeyedComponent<u8>, u8> for Shop {}
impl<I> __CanUseShop<KeyedComponent<I>, u8> for Shop {}
fn main() {}
