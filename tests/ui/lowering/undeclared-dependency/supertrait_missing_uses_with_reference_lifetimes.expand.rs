#![feature(prelude_import)]
//! Requirements over references and trait objects, whose lifetimes the declaration has to name.
//!
//! The provider names the lifetimes of its component `'s` and `'t`. `#[uses(TagFor<&'s K>)]`
//! compiles, and `#[uses(TagFor<&K>)]` gives an `E0637`. So the `[CGP-E036]` writes the lifetime of
//! each reference and of each trait object, also `'static`. A function's own reference, as in
//! `fn(&u8) -> &u8`, has no name to write. With two arguments, the function keeps the `for<'x>`
//! that the component writes.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait TagFor<T: ?Sized> {}
pub trait Local {}
pub trait CanKeep<
    'a,
    'b,
    K: 'a + 'b,
>: TagFor<&'a K> + TagFor<(&'a mut K, Vec<&'b K>)> + TagFor<Box<dyn Local + 'a>> {
    fn keep(&self, first: &'a K, second: &'b K);
}
impl<'a, 'b, __Context__, K: 'a + 'b> CanKeep<'a, 'b, K> for __Context__
where
    __Context__: TagFor<&'a K> + TagFor<(&'a mut K, Vec<&'b K>)>
        + TagFor<Box<dyn Local + 'a>>,
    __Context__: Keeper<'a, 'b, __Context__, K>,
{
    fn keep(&self, first: &'a K, second: &'b K) {
        <__Context__ as Keeper<'a, 'b, __Context__, K>>::keep(self, first, second)
    }
}
///Provider trait for [`CanKeep`]. A provider imports this trait's component key, [`KeeperComponent`], beside it.
pub trait Keeper<
    'a,
    'b,
    __Context__,
    K: 'a + 'b,
>: IsProviderFor<KeeperComponent, __Context__, (Life<'a>, Life<'b>, K)>
where
    __Context__: TagFor<&'a K> + TagFor<(&'a mut K, Vec<&'b K>)>
        + TagFor<Box<dyn Local + 'a>>,
{
    fn keep(__context__: &__Context__, first: &'a K, second: &'b K);
}
impl<'a, 'b, __Provider__, __Context__, K: 'a + 'b> Keeper<'a, 'b, __Context__, K>
for __Provider__
where
    __Context__: TagFor<&'a K> + TagFor<(&'a mut K, Vec<&'b K>)>
        + TagFor<Box<dyn Local + 'a>>,
    __Provider__: DelegateComponent<KeeperComponent>
        + IsProviderFor<KeeperComponent, __Context__, (Life<'a>, Life<'b>, K)>,
    <__Provider__ as DelegateComponent<
        KeeperComponent,
    >>::Delegate: Keeper<'a, 'b, __Context__, K>,
{
    fn keep(__context__: &__Context__, first: &'a K, second: &'b K) {
        <<__Provider__ as DelegateComponent<
            KeeperComponent,
        >>::Delegate as Keeper<'a, 'b, __Context__, K>>::keep(__context__, first, second)
    }
}
///Component marker for [`CanKeep`].
pub struct KeeperComponent;
impl<'a, 'b, __Context__, K: 'a + 'b> Keeper<'a, 'b, __Context__, K> for UseContext
where
    __Context__: TagFor<&'a K> + TagFor<(&'a mut K, Vec<&'b K>)>
        + TagFor<Box<dyn Local + 'a>>,
    __Context__: CanKeep<'a, 'b, K>,
{
    fn keep(__context__: &__Context__, first: &'a K, second: &'b K) {
        <__Context__ as CanKeep<'a, 'b, K>>::keep(__context__, first, second)
    }
}
impl<
    'a,
    'b,
    __Context__,
    K: 'a + 'b,
> IsProviderFor<KeeperComponent, __Context__, (Life<'a>, Life<'b>, K)> for UseContext
where
    __Context__: TagFor<&'a K> + TagFor<(&'a mut K, Vec<&'b K>)>
        + TagFor<Box<dyn Local + 'a>>,
    __Context__: CanKeep<'a, 'b, K>,
{}
impl<
    'a,
    'b,
    __Context__,
    K: 'a + 'b,
    __Components__,
    __Path__,
> Keeper<'a, 'b, __Context__, K> for RedirectLookup<__Components__, __Path__>
where
    __Context__: TagFor<&'a K> + TagFor<(&'a mut K, Vec<&'b K>)>
        + TagFor<Box<dyn Local + 'a>>,
    __Path__: ConcatPath<Path!(@K)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@K)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@K)>>::Output,
    >>::Delegate: Keeper<'a, 'b, __Context__, K>,
{
    fn keep(__context__: &__Context__, first: &'a K, second: &'b K) {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@K)>>::Output,
        >>::Delegate as Keeper<'a, 'b, __Context__, K>>::keep(__context__, first, second)
    }
}
impl<
    'a,
    'b,
    __Context__,
    K: 'a + 'b,
    __Components__,
    __Path__,
> IsProviderFor<KeeperComponent, __Context__, (Life<'a>, Life<'b>, K)>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: TagFor<&'a K> + TagFor<(&'a mut K, Vec<&'b K>)>
        + TagFor<Box<dyn Local + 'a>>,
    __Path__: ConcatPath<Path!(@K)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@K)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@K)>>::Output,
    >>::Delegate: Keeper<'a, 'b, __Context__, K>,
{}
impl<'s, 't, __Context__, K: 's + 't> Keeper<'s, 't, __Context__, K> for KeepNothing {
    fn keep(__context__: &__Context__, _first: &'s K, _second: &'t K) {}
}
impl<
    's,
    't,
    __Context__,
    K: 's + 't,
> IsProviderFor<KeeperComponent, __Context__, (Life<'s>, Life<'t>, K)> for KeepNothing {}
///Provider `KeepNothing` for [`Keeper`].
pub struct KeepNothing;
pub trait CanCall: TagFor<
        &'static str,
    > + TagFor<fn(&u8) -> &u8> + TagFor<for<'x> fn(&'x u8, &u8) -> &'x u8> {
    fn call(&self);
}
impl<__Context__> CanCall for __Context__
where
    __Context__: TagFor<&'static str> + TagFor<fn(&u8) -> &u8>
        + TagFor<for<'x> fn(&'x u8, &u8) -> &'x u8>,
    __Context__: Caller<__Context__>,
{
    fn call(&self) {
        <__Context__ as Caller<__Context__>>::call(self)
    }
}
///Provider trait for [`CanCall`]. A provider imports this trait's component key, [`CallerComponent`], beside it.
pub trait Caller<__Context__>: IsProviderFor<CallerComponent, __Context__, ()>
where
    __Context__: TagFor<&'static str> + TagFor<fn(&u8) -> &u8>
        + TagFor<for<'x> fn(&'x u8, &u8) -> &'x u8>,
{
    fn call(__context__: &__Context__);
}
impl<__Provider__, __Context__> Caller<__Context__> for __Provider__
where
    __Context__: TagFor<&'static str> + TagFor<fn(&u8) -> &u8>
        + TagFor<for<'x> fn(&'x u8, &u8) -> &'x u8>,
    __Provider__: DelegateComponent<CallerComponent>
        + IsProviderFor<CallerComponent, __Context__, ()>,
    <__Provider__ as DelegateComponent<CallerComponent>>::Delegate: Caller<__Context__>,
{
    fn call(__context__: &__Context__) {
        <<__Provider__ as DelegateComponent<
            CallerComponent,
        >>::Delegate as Caller<__Context__>>::call(__context__)
    }
}
///Component marker for [`CanCall`].
pub struct CallerComponent;
impl<__Context__> Caller<__Context__> for UseContext
where
    __Context__: TagFor<&'static str> + TagFor<fn(&u8) -> &u8>
        + TagFor<for<'x> fn(&'x u8, &u8) -> &'x u8>,
    __Context__: CanCall,
{
    fn call(__context__: &__Context__) {
        <__Context__ as CanCall>::call(__context__)
    }
}
impl<__Context__> IsProviderFor<CallerComponent, __Context__, ()> for UseContext
where
    __Context__: TagFor<&'static str> + TagFor<fn(&u8) -> &u8>
        + TagFor<for<'x> fn(&'x u8, &u8) -> &'x u8>,
    __Context__: CanCall,
{}
impl<__Context__, __Components__, __Path__> Caller<__Context__>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: TagFor<&'static str> + TagFor<fn(&u8) -> &u8>
        + TagFor<for<'x> fn(&'x u8, &u8) -> &'x u8>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<__Path__>>::Delegate: Caller<__Context__>,
{
    fn call(__context__: &__Context__) {
        <<__Components__ as DelegateComponent<
            __Path__,
        >>::Delegate as Caller<__Context__>>::call(__context__)
    }
}
impl<
    __Context__,
    __Components__,
    __Path__,
> IsProviderFor<CallerComponent, __Context__, ()>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: TagFor<&'static str> + TagFor<fn(&u8) -> &u8>
        + TagFor<for<'x> fn(&'x u8, &u8) -> &'x u8>,
    __Components__: DelegateComponent<__Path__>,
    <__Components__ as DelegateComponent<
        __Path__,
    >>::Delegate: IsProviderFor<CallerComponent, __Context__, ()> + Caller<__Context__>,
{}
impl<__Context__> Caller<__Context__> for CallNothing {
    fn call(__context__: &__Context__) {}
}
impl<__Context__> IsProviderFor<CallerComponent, __Context__, ()> for CallNothing {}
///Provider `CallNothing` for [`Caller`].
pub struct CallNothing;
fn main() {}
