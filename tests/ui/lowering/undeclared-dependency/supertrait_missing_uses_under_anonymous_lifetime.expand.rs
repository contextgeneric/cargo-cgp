#![feature(prelude_import)]
//! A provider that leaves the lifetime of its component without a name, as `Keeper<'_, K>`.
//!
//! The component requires `TagFor<&'a K>` of the context. The provider has no name for that
//! lifetime, so the help writes `#[uses(TagFor<&K>)]`, which gives an `E0637`. The fix is to name
//! the lifetime, as `impl<'a, K: 'a> Keeper<'a, K>`, and to declare `TagFor<&'a K>`. Nothing says
//! so.
//!
//! CGP error class: undeclared dependency (https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cgp/errors/lowering/undeclared-dependency.md).
//!
//! Issue: https://github.com/contextgeneric/cgp-knowledge-base/blob/main/cargo-cgp/issues/usability.md
extern crate std;
#[prelude_import]
use std::prelude::rust_2024::*;
use cgp::prelude::*;
pub trait TagFor<T> {}
pub trait CanKeep<'a, K: 'a>: TagFor<&'a K> {
    fn keep(&self, value: &'a K);
}
impl<'a, __Context__, K: 'a> CanKeep<'a, K> for __Context__
where
    __Context__: TagFor<&'a K>,
    __Context__: Keeper<'a, __Context__, K>,
{
    fn keep(&self, value: &'a K) {
        __Context__::keep(self, value)
    }
}
///Provider trait for [`CanKeep`]. A provider imports this trait's component key, [`KeeperComponent`], beside it.
pub trait Keeper<
    'a,
    __Context__,
    K: 'a,
>: IsProviderFor<KeeperComponent, __Context__, (Life<'a>, K)>
where
    __Context__: TagFor<&'a K>,
{
    fn keep(__context__: &__Context__, value: &'a K);
}
impl<'a, __Provider__, __Context__, K: 'a> Keeper<'a, __Context__, K> for __Provider__
where
    __Context__: TagFor<&'a K>,
    __Provider__: DelegateComponent<KeeperComponent>
        + IsProviderFor<KeeperComponent, __Context__, (Life<'a>, K)>,
    <__Provider__ as DelegateComponent<
        KeeperComponent,
    >>::Delegate: Keeper<'a, __Context__, K>,
{
    fn keep(__context__: &__Context__, value: &'a K) {
        <__Provider__ as DelegateComponent<
            KeeperComponent,
        >>::Delegate::keep(__context__, value)
    }
}
///Component marker for [`CanKeep`].
pub struct KeeperComponent;
impl<'a, __Context__, K: 'a> Keeper<'a, __Context__, K> for UseContext
where
    __Context__: TagFor<&'a K>,
    __Context__: CanKeep<'a, K>,
{
    fn keep(__context__: &__Context__, value: &'a K) {
        __Context__::keep(__context__, value)
    }
}
impl<'a, __Context__, K: 'a> IsProviderFor<KeeperComponent, __Context__, (Life<'a>, K)>
for UseContext
where
    __Context__: TagFor<&'a K>,
    __Context__: CanKeep<'a, K>,
{}
impl<'a, __Context__, K: 'a, __Components__, __Path__> Keeper<'a, __Context__, K>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: TagFor<&'a K>,
    __Path__: ConcatPath<Path!(@K)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@K)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@K)>>::Output,
    >>::Delegate: Keeper<'a, __Context__, K>,
{
    fn keep(__context__: &__Context__, value: &'a K) {
        <__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@K)>>::Output,
        >>::Delegate::keep(__context__, value)
    }
}
impl<
    'a,
    __Context__,
    K: 'a,
    __Components__,
    __Path__,
> IsProviderFor<KeeperComponent, __Context__, (Life<'a>, K)>
for RedirectLookup<__Components__, __Path__>
where
    __Context__: TagFor<&'a K>,
    __Path__: ConcatPath<Path!(@K)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@K)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@K)>>::Output,
    >>::Delegate: Keeper<'a, __Context__, K>,
{}
impl<__Context__, K> Keeper<'_, __Context__, K> for KeepNothing {
    fn keep(__context__: &__Context__, _value: &K) {}
}
impl<__Context__, K> IsProviderFor<KeeperComponent, __Context__, (Life<'_>, K)>
for KeepNothing {}
///Provider `KeepNothing` for [`Keeper`].
pub struct KeepNothing;
fn main() {}
